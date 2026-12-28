import Foundation

extension SocialService {
    func likeState(of post: FeedPost) -> LikeState {
        likeOverrides[post.id] ?? LikeState(liked: post.liked, count: post.likes)
    }

    func commentCount(of post: FeedPost) -> UInt64 {
        commentCounts[post.id] ?? post.comments
    }

    func toggleLike(_ post: FeedPost) async {
        let previous = likeState(of: post)
        let likes = !previous.liked
        let count = likes ? previous.count + 1 : previous.count - min(previous.count, 1)
        likeOverrides[post.id] = LikeState(liked: likes, count: count)
        do {
            let response = try await sendLike(likes, on: post.id)
            likeOverrides[post.id] = LikeState(liked: response.liked, count: response.likes)
        } catch {
            likeOverrides[post.id] = previous
        }
    }

    func comments(of post: FeedPost) async -> [FeedPost]? {
        guard let loaded: [FeedPost] = try? await read("/v0/posts/\(post.id)/comments") else { return nil }
        commentCounts[post.id] = UInt64(loaded.count)
        return await unsealed(loaded)
    }

    func likers(of post: FeedPost) async -> [Profile] {
        await unsealed((try? await read("/v0/posts/\(post.id)/likes")) ?? [Profile]())
    }

    func comment(_ text: String, on post: FeedPost) async throws {
        guard let parent = Data(hexString: post.id) else { throw CoreError.InvalidPost }
        _ = try await retryingSession {
            guard let owner = post.circle, let circle = await self.circle(of: owner) else {
                return try await self.sign(body: .comment(text: text), origin: .typed, parent: parent)
            }
            let sealed = try self.sealedPost(.comment(text: text), circle: circle)
            return try await self.sign(body: sealed.body, origin: .typed, parent: parent, envelope: sealed.envelope)
        }
        commentCounts[post.id] = commentCount(of: post) + 1
    }

    private func sendLike(_ likes: Bool, on post: String) async throws -> LikeResponse {
        try await retryingSession {
            guard let client = await self.sessionClient(), let identity = self.identity,
                  let postId = Data(hexString: post) else { throw NetworkError.notRegistered }
            let timestamp = Clock.nowMs
            let message = try likeBytes(
                accountId: identity.account, postId: postId, likes: likes, timestampMs: UInt64(max(timestamp, 0))
            )
            let request = LikeRequest(
                post: post, likes: likes, timestampMs: timestamp, signature: try await identity.sign(message)
            )
            let (response, _): (LikeResponse, RequestStats) = try await client.post("/v0/likes", request)
            return response
        }
    }
}
