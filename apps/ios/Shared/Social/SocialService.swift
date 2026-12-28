import Foundation
import Observation

@MainActor
@Observable
final class SocialService {
    static let shared = SocialService()
    nonisolated static let feedKinds = "0,1,2"
    nonisolated static let gridKinds = "0,1"

    private(set) var feed: [FeedPost] = []
    private(set) var followingFeed: [FeedPost] = []
    private(set) var stories: [FeedPost] = []
    private(set) var followOverrides: [String: FollowState] = [:]
    var likeOverrides: [String: LikeState] = [:]
    var commentCounts: [String: UInt64] = [:]
    private(set) var followChanges = 0
    private(set) var hasLoaded = false
    private(set) var loadFailed = false
    var seenStories: Set<String> = []
    var pendingRequests = 0
    var identity: SocialIdentity?
    var token: String? = SocialIdentity.storedToken
    @ObservationIgnored var registering: Task<Bool, Never>?
    var me = MyProfile.load(fallbackName: NodeModel.shared.settings.deviceName, wasPrivate: UserDefaults.standard.bool(forKey: "social.private"))
    let node = NodeModel.shared
    @ObservationIgnored let mediaCache = NSCache<NSString, NSData>()
    @ObservationIgnored var circles: [String: SealCircle] = [:]
    @ObservationIgnored var sealedMediaOwners: [String: String] = [:]
    @ObservationIgnored var openedProfiles: [String: Profile] = [:]
    @ObservationIgnored var circleSynced = false

    var followsSomeone: Bool {
        followingFeed.contains { $0.author != myAccount }
    }

    func refresh() async {
        await keepProfileCurrent()
        do {
            feed = await unsealed(try await read("/v0/posts", query: [URLQueryItem(name: "kinds", value: Self.feedKinds)]))
            if let loaded: [FeedPost] = try? await read("/v0/posts", query: following(Self.feedKinds)) {
                followingFeed = await unsealed(loaded)
            }
            stories = await loadStories()
            loadFailed = false
            await keepCircle()
        } catch {
            loadFailed = true
        }
        hasLoaded = true
    }

    func posts(by author: String, kinds: String) async -> [FeedPost] {
        let query = [URLQueryItem(name: "author", value: author), URLQueryItem(name: "kinds", value: kinds)]
        return await unsealed((try? await read("/v0/posts", query: query)) ?? [])
    }

    func provenance(of id: String) async -> Provenance? {
        try? await read("/v0/posts/\(id)")
    }

    func publish(_ composed: ComposedPost) async throws -> String {
        try await retryingSession {
            guard self.isPrivate else {
                for file in composed.files { try await self.upload(file) }
                return try await self.sign(body: composed.body, origin: composed.origin, parent: nil)
            }
            let circle = try self.localCircle()
            for file in composed.files { try await self.uploadSealed(file, circle: circle) }
            let sealed = try self.sealedPost(composed.body, circle: circle)
            return try await self.sign(body: sealed.body, origin: composed.origin, parent: nil, envelope: sealed.envelope)
        }
    }

    func repost(_ post: FeedPost) async throws -> String {
        guard !post.sealed, let parent = Data(hexString: post.id), let origin = PostOrigin(rawValue: post.origin),
              let body = Self.body(of: post) else { throw CoreError.InvalidPost }
        return try await retryingSession { try await self.sign(body: body, origin: origin, parent: parent) }
    }

    func verify(_ data: Data, mime: String) async -> Verdict? {
        guard let client = try? NetworkClient(settings: node.settings, deviceId: nil) else { return nil }
        let result: (Verdict, RequestStats)? = try? await client.upload("/verify/file", data: data, type: mime)
        return result?.0
    }

    func publicLink(for post: FeedPost) -> URL? {
        node.settings.server?.appending(path: "p/\(post.id)")
    }

    func followState(of account: String, default value: FollowState) -> FollowState {
        followOverrides[account] ?? value
    }

    func record(_ state: FollowState, of account: String) {
        followOverrides[account] = state
        followChanges += 1
    }

    func recordDecision() {
        followChanges += 1
    }

    var isPrivate: Bool { me.isPrivate }

    func search(_ words: String) async -> [Profile] {
        let cleaned = words.trimmingCharacters(in: .whitespaces).trimmingCharacters(in: CharacterSet(charactersIn: "@"))
        guard !cleaned.isEmpty else { return [] }
        return await unsealed((try? await read("/v0/profiles/search", query: [URLQueryItem(name: "q", value: cleaned)])) ?? [Profile]())
    }

    var myAccount: String? {
        identity?.hex
    }

    private func following(_ kinds: String) -> [URLQueryItem] {
        [URLQueryItem(name: "following", value: "true"), URLQueryItem(name: "kinds", value: kinds)]
    }

    private func loadStories() async -> [FeedPost] {
        let kinds = URLQueryItem(name: "kinds", value: "3")
        let query = followsSomeone ? [URLQueryItem(name: "following", value: "true"), kinds] : [kinds]
        guard let loaded: [FeedPost] = try? await read("/v0/posts", query: query) else { return stories }
        return await unsealed(loaded).reversed()
    }

    private func upload(_ file: MediaFile) async throws {
        guard let client = await sessionClient() else { throw NetworkError.notRegistered }
        let _: (MediaStored, RequestStats) = try await client.upload("/v0/media", data: file.data, type: file.mime)
    }

    func sign(body: DraftBody, origin: PostOrigin, parent: Data?, envelope: Data? = nil) async throws -> String {
        guard let client = await sessionClient(), let identity else { throw NetworkError.notRegistered }
        let draft = PostDraft(
            authorKey: identity.key.publicKey, body: body, origin: origin.rawValue,
            parent: parent, createdMs: UInt64(max(Clock.nowMs, 0))
        )
        let message = try postSigningBytes(draft: draft)
        let key = identity.key
        let signature = try await Task.detached(priority: .userInitiated) { try key.sign(message) }.value
        let published = try signedPost(draft: draft, signature: signature)
        let (response, _): (PublishResponse, RequestStats) = try await client.post(
            "/v0/posts", PublishRequest(post: published.bytes.base64EncodedString(), envelope: envelope?.hex)
        )
        await refresh()
        return response.id
    }

    private static func body(of post: FeedPost) -> DraftBody? {
        let media = post.media.flatMap { Data(hexString: $0) }
        switch post.kind {
        case .photo: return media.map { .photo(photo: $0, caption: post.text) }
        case .video:
            guard let media, let cover = post.cover.flatMap({ Data(hexString: $0) }) else { return nil }
            return .video(video: media, cover: cover, caption: post.text)
        case .sweet: return .sweet(text: post.text, photo: media)
        case .story, .comment: return nil
        }
    }

    private func keepCircle() async {
        guard isPrivate, !circleSynced else { return }
        circleSynced = true
        await syncCircle()
    }
}
