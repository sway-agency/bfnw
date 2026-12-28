import Foundation

extension SocialService {
    func circle(of owner: String, epoch: UInt64? = nil) async -> SealCircle? {
        if owner == myAccount, let local = SealKeyring.currentCircle(), epoch.map({ $0 <= local.epoch }) ?? true {
            return SealCircle(owner: owner, epoch: local.epoch, key: local.key)
        }
        if let cached = circles[owner], epoch.map({ $0 <= cached.epoch }) ?? true { return cached }
        guard let grant: CircleGrant = try? await read("/v0/circle/\(owner)"),
              let wrapped = Data(hexString: grant.wrapped),
              let keys = try? SealKeyring.keys(),
              let key = try? unwrapCircleKey(private: keys.private, wrapped: wrapped) else { return nil }
        let circle = SealCircle(owner: owner, epoch: grant.epoch, key: key)
        circles[owner] = circle
        if owner == myAccount { try? SealKeyring.store(circle: key, epoch: grant.epoch) }
        return circle
    }

    func unsealed(_ posts: [FeedPost]) async -> [FeedPost] {
        var opened: [FeedPost] = []
        for post in posts { opened.append(await unsealed(post)) }
        return await withSealedAuthors(opened)
    }

    func unsealed(_ profile: Profile) async -> Profile {
        guard let sealed = profile.sealed else { return profile }
        if let opened = openedProfiles[profile.account] { return opened }
        guard let owner = Data(hexString: profile.account), let commitment = Data(hexString: sealed.commitment),
              let envelope = Data(hexString: sealed.envelope),
              let circle = await circle(of: profile.account, epoch: sealed.epoch),
              case .open(let name, let bio, let avatar)? = try? openProfile(
                  circle: circle.key, owner: owner, commitment: commitment, envelope: envelope
              ) else { return profile }
        if let avatar { sealedMediaOwners[avatar.hex] = profile.account }
        let opened = profile.opened(name: name, bio: bio, avatar: avatar?.hex)
        openedProfiles[profile.account] = opened
        return opened
    }

    func unsealed(_ profiles: [Profile]) async -> [Profile] {
        var opened: [Profile] = []
        for profile in profiles { opened.append(await unsealed(profile)) }
        return opened
    }

    func sealedMedia(hash: String, owner: String) async -> Data? {
        guard let circle = await circle(of: owner), let ownerId = Data(hexString: owner),
              let plainHash = Data(hexString: hash),
              let sealed = try? await raw("/v0/sealed/media/\(owner)/\(hash)") else { return nil }
        return try? openMedia(circle: circle.key, owner: ownerId, hash: plainHash, sealed: sealed)
    }

    func raw(_ path: String) async throws -> Data {
        try await retryingSession {
            guard let client = await self.sessionClient() else { throw NetworkError.notRegistered }
            return try await client.raw(path)
        }
    }

    private func unsealed(_ post: FeedPost) async -> FeedPost {
        guard post.sealed, let circleOwner = post.circle, let owner = Data(hexString: circleOwner),
              let envelope = post.envelope.flatMap({ Data(hexString: $0) }),
              let bytes = post.bytes.flatMap({ Data(hexString: $0) }),
              let circle = await circle(of: circleOwner, epoch: post.epoch),
              let body = try? openPost(circle: circle.key, owner: owner, post: bytes, envelope: envelope) else { return post }
        let opened = post.opened(with: body)
        for hash in [opened.media, opened.cover].compactMap({ $0 }) { sealedMediaOwners[hash] = circleOwner }
        return opened
    }

    private func withSealedAuthors(_ posts: [FeedPost]) async -> [FeedPost] {
        let hidden = Set(posts.filter { $0.authorPrivate && $0.authorAvatar == nil }.map(\.author))
        var faces: [String: Profile] = [:]
        for account in hidden {
            if let profile = await profile(of: account), profile.sealed != nil { faces[account] = profile }
        }
        return posts.map { post in faces[post.author].map { post.withAuthor($0) } ?? post }
    }
}
