import Foundation

enum PostKind: UInt8, Decodable, Sendable {
    case photo = 0
    case video = 1
    case sweet = 2
    case story = 3
    case comment = 4
}

struct FeedPost: Decodable, Identifiable, Hashable, Sendable {
    let id: String
    let author: String
    var authorName: String?
    let authorUsername: String?
    var authorAvatar: String?
    let kind: PostKind
    var media: String?
    let mime: String?
    var cover: String?
    var text: String
    let origin: UInt8
    let parent: String?
    let root: String
    let createdMs: Int64?
    let blockHeight: UInt64?
    let includedAtMs: Int64?
    let reposts: UInt64
    let authorPrivate: Bool
    let expiresMs: Int64?
    let likes: UInt64
    let liked: Bool
    let comments: UInt64
    let sealed: Bool
    let envelope: String?
    let epoch: UInt64?
    let circle: String?
    let bytes: String?

    var isVideo: Bool { kind == .video || (kind == .story && (mime?.hasPrefix("video/") ?? false)) }
    var preview: String? { cover ?? media }
    var isCaptured: Bool { origin == PostOrigin.captured.rawValue }
    var isRepost: Bool { parent != nil }
    var isInscribed: Bool { blockHeight != nil }
    var date: Date { min(Date(timeIntervalSince1970: TimeInterval(createdMs ?? 0) / 1000), .now) }
    var handle: String { authorUsername ?? authorName ?? String(localized: "post.unknown") }
}

struct Provenance: Decodable, Sendable {
    let post: FeedPost
    let lineage: [FeedPost]
    let reposts: [FeedPost]
}

struct MediaStored: Decodable {
    let hash: String
    let sizeBytes: Int
    let fingerprinted: Bool
}

struct PublishRequest: Encodable {
    let post: String
    let envelope: String?
}

struct PublishResponse: Decodable {
    let id: String
    let status: String
    let checkUs: Int64
}

enum PostOrigin: UInt8, Sendable {
    case typed = 0
    case imported = 1
    case captured = 2
}

struct MediaFile: Sendable {
    let data: Data
    let mime: String
    let origin: PostOrigin
}

enum ComposedPost: Sendable {
    static let sweetMaxCharacters = 140

    case photo(MediaFile, caption: String)
    case video(MediaFile, cover: MediaFile, caption: String)
    case sweet(String, photo: MediaFile?)
    case story(MediaFile)

    var files: [MediaFile] {
        switch self {
        case .photo(let photo, _): [photo]
        case .video(let video, let cover, _): [video, cover]
        case .sweet(_, let photo): photo.map { [$0] } ?? []
        case .story(let media): [media]
        }
    }

    var origin: PostOrigin {
        files.first?.origin ?? .typed
    }

    var body: DraftBody {
        switch self {
        case .photo(let photo, let caption): .photo(photo: hashContent(content: photo.data), caption: caption)
        case .video(let video, let cover, let caption):
            .video(video: hashContent(content: video.data), cover: hashContent(content: cover.data), caption: caption)
        case .sweet(let text, let photo): .sweet(text: text, photo: photo.map { hashContent(content: $0.data) })
        case .story(let media): .story(media: hashContent(content: media.data))
        }
    }
}

struct Verdict: Decodable, Sendable {
    let contentHash: String
    let sizeBytes: Int
    let exact: [FeedPost]
    let similar: [SimilarPost]
    let privateMatches: Int

    var isKnown: Bool { !exact.isEmpty || !similar.isEmpty || privateMatches > 0 }
}

extension Verdict {
    init(linked post: FeedPost) {
        self.init(contentHash: post.id, sizeBytes: 0, exact: [post], similar: [], privateMatches: 0)
    }
}

struct SimilarPost: Decodable, Sendable, Identifiable {
    let distance: UInt32
    let post: FeedPost

    var id: String { post.id }
}

enum FollowState: String, Decodable, Sendable {
    case none, requested, following
}

struct Profile: Decodable, Identifiable, Hashable, Sendable {
    let account: String
    let username: String
    let shortAddress: String
    var name: String?
    var bio: String?
    var avatar: String?
    let joinedMs: Int64
    let `private`: Bool
    let open: Bool
    let posts: Int?
    let followers: Int?
    let following: Int?
    let followState: FollowState
    let pendingRequests: Int
    let sealKey: String?
    let sealed: SealedDetailsView?

    var id: String { account }
    var displayName: String { name.flatMap { $0.isEmpty ? nil : $0 } ?? username }
}

struct SocialProfileRequest: Encodable {
    let socialKey: String
    let username: String
    let sealKey: String
    let name: String?
    let bio: String?
    let avatar: String?
    let commitment: String?
    let detailsEnvelope: String?
    let detailsEpoch: UInt64?
    let timestampMs: Int64
    let signature: String
}

struct SocialProfileResponse: Decodable {
    let account: String
    let token: String
}

struct FollowRequest: Encodable {
    let followee: String
    let follows: Bool
    let timestampMs: Int64
    let signature: String
}

struct DecisionRequest: Encodable {
    let follower: String
    let accepts: Bool
    let timestampMs: Int64
    let signature: String
}

struct FollowResponse: Decodable {
    let state: FollowState
}

enum FollowList: Hashable {
    case followers, following

    var path: String {
        switch self {
        case .followers: "followers"
        case .following: "following"
        }
    }
}
