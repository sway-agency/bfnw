import Foundation

extension SocialService {
    private static let saltLength = 32
    private static let nonceLength = 24
    private static let randomnessLength = 32
    private static let circleKeyLength = 32

    func localCircle() throws -> SealCircle {
        guard let me = myAccount else { throw NetworkError.notRegistered }
        if let current = SealKeyring.currentCircle() { return SealCircle(owner: me, epoch: current.epoch, key: current.key) }
        let key = try SealKeyring.random(Self.circleKeyLength)
        try SealKeyring.store(circle: key, epoch: 1)
        return SealCircle(owner: me, epoch: 1, key: key)
    }

    func syncCircle() async {
        guard isPrivate, let circle = try? localCircle(), let keys = try? SealKeyring.keys() else { return }
        let held: CircleGrant? = try? await read("/v0/circle/\(circle.owner)")
        if held?.epoch != circle.epoch {
            guard let mine = entry(circle.owner, sealKey: keys.public, circle: circle) else { return }
            guard await send(CircleRequest(epoch: circle.epoch, replace: true, keys: [mine])) else { return }
        }
        let pending: [ProfileCardProof] = (try? await read("/v0/circle/pending")) ?? []
        let entries = pending.compactMap { proof in verifiedKey(proof).flatMap { entry(proof.account, sealKey: $0, circle: circle) } }
        if !entries.isEmpty { _ = await send(CircleRequest(epoch: circle.epoch, replace: false, keys: entries)) }
        await resealOlder()
    }

    func removeFollower(_ account: String) async throws {
        try await decide(false, for: account)
        let next = (SealKeyring.currentCircle()?.epoch ?? 0) + 1
        try SealKeyring.store(circle: try SealKeyring.random(Self.circleKeyLength), epoch: next)
        await syncCircle()
    }

    func sealedPost(_ inner: DraftBody, circle: SealCircle) throws -> SealedPost {
        guard let owner = Data(hexString: circle.owner) else { throw NetworkError.notRegistered }
        return try sealPost(
            circle: circle.key, owner: owner, inner: inner,
            salt: try SealKeyring.random(Self.saltLength), nonce: try SealKeyring.random(Self.nonceLength)
        )
    }

    func sealedFace(_ face: FaceDraft) throws -> (SealedProfile, epoch: UInt64) {
        let circle = try localCircle()
        guard let owner = Data(hexString: circle.owner) else { throw NetworkError.notRegistered }
        let sealed = try sealProfile(
            circle: circle.key, owner: owner, details: face,
            salt: try SealKeyring.random(Self.saltLength), nonce: try SealKeyring.random(Self.nonceLength)
        )
        return (sealed, circle.epoch)
    }

    func uploadSealed(_ file: MediaFile, circle: SealCircle) async throws {
        guard let client = await sessionClient(), let owner = Data(hexString: circle.owner) else {
            throw NetworkError.notRegistered
        }
        let sealed = try sealMedia(circle: circle.key, owner: owner, plain: file.data, nonce: try SealKeyring.random(Self.nonceLength))
        let headers = ["x-plain-hash": hashContent(content: file.data).hex, "x-seal-epoch": String(circle.epoch)]
        let _: (SealedMediaStored, RequestStats) = try await client.upload(
            "/v0/sealed/media", data: sealed, type: file.mime, headers: headers
        )
    }

    private func resealOlder() async {
        guard let current = try? localCircle(), let owner = Data(hexString: current.owner),
              let mine: SealedMine = try? await read("/v0/sealed/mine") else { return }
        let older = SealKeyring.circles()
        for item in mine.envelopes where item.epoch < current.epoch {
            guard let old = older[item.epoch], let sealed = Data(hexString: item.envelope), let digest = Data(hexString: item.commitment),
                  let moved = resealed(old, current, sealed, .post, owner, digest) else { continue }
            await put("/v0/sealed/envelopes/\(item.post)", EnvelopeUpdate(epoch: current.epoch, envelope: moved.hex))
        }
        for item in mine.media where item.epoch < current.epoch {
            guard let old = older[item.epoch], let digest = Data(hexString: item.hash),
                  let sealed = try? await raw("/v0/sealed/media/\(current.owner)/\(item.hash)"),
                  let moved = resealed(old, current, sealed, .media, owner, digest) else { continue }
            await reupload(moved, item: item, epoch: current.epoch)
        }
        if let details = mine.details, details.epoch < current.epoch, let old = older[details.epoch],
           let sealed = Data(hexString: details.envelope), let digest = Data(hexString: details.commitment),
           let moved = resealed(old, current, sealed, .profile, owner, digest) {
            await put("/v0/sealed/profile", EnvelopeUpdate(epoch: current.epoch, envelope: moved.hex))
        }
    }

    private func resealed(_ old: Data, _ current: SealCircle, _ sealed: Data, _ use: SealUse, _ owner: Data, _ digest: Data) -> Data? {
        guard let nonce = try? SealKeyring.random(Self.nonceLength) else { return nil }
        return try? reseal(
            oldCircle: old, newCircle: current.key, sealed: sealed, purpose: use, owner: owner, digest: digest, nonce: nonce
        )
    }

    private func reupload(_ sealed: Data, item: SealedMediaItem, epoch: UInt64) async {
        guard let client = await sessionClient() else { return }
        let headers = ["x-plain-hash": item.hash, "x-seal-epoch": String(epoch)]
        let _: (SealedMediaStored, RequestStats)? = try? await client.upload(
            "/v0/sealed/media", data: sealed, type: item.mime, headers: headers
        )
    }

    private func entry(_ member: String, sealKey: Data, circle: SealCircle) -> CircleEntry? {
        guard let randomness = try? SealKeyring.random(Self.randomnessLength),
              let wrapped = try? wrapCircleKey(public: sealKey, circle: circle.key, randomness: randomness) else { return nil }
        return CircleEntry(member: member, wrapped: wrapped.hex)
    }

    private func verifiedKey(_ proof: ProfileCardProof) -> Data? {
        guard let account = Data(hexString: proof.account), let social = Data(hexString: proof.socialKey),
              let sealKey = Data(hexString: proof.sealKey), let signature = Data(hexString: proof.signature) else { return nil }
        let face: FaceDraft = proof.commitment.flatMap { Data(hexString: $0) }.map { .sealed(commitment: $0) }
            ?? .open(name: proof.name ?? "", bio: proof.bio ?? "", avatar: proof.avatar.flatMap { Data(hexString: $0) })
        let draft = ProfileDraft(username: proof.username, sealKey: sealKey, face: face)
        return try? verifiedSealKey(
            accountId: account, socialKey: social, draft: draft, timestampMs: proof.timestampMs, signature: signature
        )
    }

    private func send(_ request: CircleRequest) async -> Bool {
        guard let client = await sessionClient() else { return false }
        let response: (CircleResponse, RequestStats)? = try? await client.post("/v0/circle", request)
        return response != nil
    }

    private func put(_ path: String, _ body: EnvelopeUpdate) async {
        guard let client = await sessionClient() else { return }
        try? await client.put(path, body)
    }
}
