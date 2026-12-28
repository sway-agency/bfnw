import Foundation

extension SocialService {
    func profile(of account: String) async -> Profile? {
        guard let profile: Profile = await fetch("/v0/profiles/\(account)") else { return nil }
        return await unsealed(profile)
    }

    func profiles(_ list: FollowList, of account: String) async -> [Profile] {
        await unsealed(await fetch("/v0/profiles/\(account)/\(list.path)") ?? [Profile]())
    }

    func requests() async -> [Profile] {
        await unsealed(await fetch("/v0/follows/requests") ?? [Profile]())
    }

    func setFollow(_ follows: Bool, of target: String) async throws -> FollowState {
        try await retryingSession {
            guard let client = await self.sessionClient(), let identity = self.identity,
                  let targetAccount = Data(hexString: target) else { throw NetworkError.notRegistered }
            let timestamp = Clock.nowMs
            let message = try followBytes(
                accountId: identity.account, target: targetAccount, follows: follows, timestampMs: UInt64(max(timestamp, 0))
            )
            let request = FollowRequest(
                followee: target, follows: follows, timestampMs: timestamp, signature: try await identity.sign(message)
            )
            let (response, _): (FollowResponse, RequestStats) = try await client.post("/v0/follows", request)
            self.record(response.state, of: target)
            await self.refresh()
            return response.state
        }
    }

    func decide(_ accepts: Bool, for follower: String) async throws {
        try await retryingSession {
            guard let client = await self.sessionClient(), let identity = self.identity,
                  let followerAccount = Data(hexString: follower) else { throw NetworkError.notRegistered }
            let timestamp = Clock.nowMs
            let message = try followDecisionBytes(
                owner: identity.account, follower: followerAccount, accepts: accepts, timestampMs: UInt64(max(timestamp, 0))
            )
            let request = DecisionRequest(
                follower: follower, accepts: accepts, timestampMs: timestamp, signature: try await identity.sign(message)
            )
            let _: (FollowResponse, RequestStats) = try await client.post("/v0/follows/decision", request)
            self.recordDecision()
            if accepts { await self.syncCircle() }
        }
    }

    private func fetch<Response: Decodable>(_ path: String) async -> Response? {
        try? await read(path)
    }
}
