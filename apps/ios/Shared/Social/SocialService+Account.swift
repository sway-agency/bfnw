import Foundation

extension SocialService {
    private static let registrationAttempts = 5
    private static let sealKeyPublished = "social.sealKey.published"

    func sessionClient() async -> NetworkClient? {
        guard await ensureProfile() else { return nil }
        return try? NetworkClient(settings: node.settings, deviceId: nil, socialToken: token)
    }

    func ensureProfile() async -> Bool {
        if identity == nil { identity = try? SocialIdentity.load() }
        if token != nil { return identity != nil }
        if let registering { return await registering.value }
        let task = Task { await register() }
        registering = task
        defer { registering = nil }
        return await task.value
    }

    func read<Response: Decodable>(_ path: String, query: [URLQueryItem] = []) async throws -> Response {
        try await retryingSession {
            guard let client = await self.sessionClient() else { throw NetworkError.notRegistered }
            let (response, _): (Response, RequestStats) = try await client.get(path, query: query)
            return response
        }
    }

    @discardableResult
    func saveProfile(private hidden: Bool) async -> Bool {
        var next = me
        next.isPrivate = hidden
        return await save(next) == .saved
    }

    func save(_ profile: MyProfile) async -> ProfileSaveResult {
        guard let keys = try? SealKeyring.keys() else { return .failed }
        let open = profile.draft(sealKey: keys.public)
        if let issue = profileIssue(draft: open) { return .invalid(issue) }
        guard let identity, let client = try? NetworkClient(settings: node.settings, deviceId: nil) else { return .failed }
        do {
            let request = try await profileRequest(profile, open: open, identity: identity)
            let (response, _): (SocialProfileResponse, RequestStats) = try await client.post("/v0/social/profile", request)
            try SocialIdentity.store(token: response.token)
            token = response.token
            me = profile
            me.store()
            UserDefaults.standard.set(true, forKey: Self.sealKeyPublished)
            recordDecision()
            if profile.isPrivate { await sealAvatar(of: profile) }
            circleSynced = false
            Task { await self.syncCircle() }
            return .saved
        } catch NetworkError.status(409, _) {
            return .taken
        } catch {
            return .failed
        }
    }

    func keepProfileCurrent() async {
        guard token != nil, !UserDefaults.standard.bool(forKey: Self.sealKeyPublished) else { return }
        _ = await save(me)
    }

    private func profileRequest(_ profile: MyProfile, open: ProfileDraft, identity: SocialIdentity) async throws -> SocialProfileRequest {
        let sealed = profile.isPrivate ? try sealedFace(open.face) : nil
        let face = sealed.map { FaceDraft.sealed(commitment: $0.0.commitment) } ?? open.face
        let draft = ProfileDraft(username: open.username, sealKey: open.sealKey, face: face)
        let timestamp = Clock.nowMs
        let message = try profileBytes(accountId: identity.account, draft: draft, timestampMs: UInt64(max(timestamp, 0)))
        return SocialProfileRequest(
            socialKey: identity.key.publicKey.base64EncodedString(), username: draft.username, sealKey: draft.sealKey.hex,
            name: sealed == nil ? profile.trimmedName : nil, bio: sealed == nil ? profile.bio : nil,
            avatar: sealed == nil ? profile.avatar : nil, commitment: sealed?.0.commitment.hex,
            detailsEnvelope: sealed?.0.envelope.hex, detailsEpoch: sealed?.epoch,
            timestampMs: timestamp, signature: try await identity.sign(message)
        )
    }

    private func sealAvatar(of profile: MyProfile) async {
        guard let avatar = profile.avatar, let me = myAccount, let circle = try? localCircle(),
              let data = await media(hash: avatar) else { return }
        try? await uploadSealed(MediaFile(data: data, mime: "image/jpeg", origin: .imported), circle: circle)
        sealedMediaOwners[avatar] = me
        openedProfiles[me] = nil
    }

    func uploadAvatar(_ file: MediaFile) async throws -> String {
        if isPrivate, let me = myAccount {
            try await uploadSealed(file, circle: try localCircle())
            let hash = hashContent(content: file.data).hex
            sealedMediaOwners[hash] = me
            return hash
        }
        guard let client = await sessionClient() else { throw NetworkError.notRegistered }
        let (stored, _): (MediaStored, RequestStats) = try await client.upload("/v0/media", data: file.data, type: file.mime)
        return stored.hash
    }

    func retryingSession<Value>(_ action: () async throws -> Value) async throws -> Value {
        do {
            return try await action()
        } catch NetworkError.status(401, let reason) {
            token = nil
            guard await register() else { throw NetworkError.status(401, reason) }
            return try await action()
        }
    }

    private func register() async -> Bool {
        if identity == nil { identity = try? SocialIdentity.load() }
        if me.name.isEmpty { me = MyProfile.load(fallbackName: node.settings.deviceName, wasPrivate: me.isPrivate) }
        var candidate = me
        for _ in 0..<Self.registrationAttempts {
            switch await save(candidate) {
            case .saved: return true
            case .taken: candidate = candidate.withSuffix()
            case .invalid, .failed: return false
            }
        }
        return false
    }
}
