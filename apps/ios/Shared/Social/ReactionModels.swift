import Foundation

struct LikeState: Equatable, Sendable {
    let liked: Bool
    let count: UInt64
}

struct LikeRequest: Encodable {
    let post: String
    let likes: Bool
    let timestampMs: Int64
    let signature: String
}

struct LikeResponse: Decodable {
    let likes: UInt64
    let liked: Bool
}
