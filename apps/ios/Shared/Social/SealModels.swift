import Foundation

struct SealedDetailsView: Decodable, Hashable, Sendable {
    let commitment: String
    let envelope: String
    let epoch: UInt64
}

struct CircleGrant: Decodable, Sendable {
    let epoch: UInt64
    let wrapped: String
}

struct CircleEntry: Encodable, Sendable {
    let member: String
    let wrapped: String
}

struct CircleRequest: Encodable, Sendable {
    let epoch: UInt64
    let replace: Bool
    let keys: [CircleEntry]
}

struct CircleResponse: Decodable, Sendable {
    let epoch: UInt64
}

struct ProfileCardProof: Decodable, Sendable {
    let account: String
    let socialKey: String
    let username: String
    let sealKey: String
    let name: String?
    let bio: String?
    let avatar: String?
    let commitment: String?
    let timestampMs: UInt64
    let signature: String
}

struct SealedMine: Decodable, Sendable {
    let epoch: UInt64
    let envelopes: [SealedEnvelopeItem]
    let media: [SealedMediaItem]
    let details: SealedDetailsView?
}

struct SealedEnvelopeItem: Decodable, Sendable {
    let post: String
    let commitment: String
    let epoch: UInt64
    let envelope: String
}

struct SealedMediaItem: Decodable, Sendable {
    let hash: String
    let epoch: UInt64
    let mime: String
}

struct EnvelopeUpdate: Encodable, Sendable {
    let epoch: UInt64
    let envelope: String
}

struct SealedMediaStored: Decodable, Sendable {
    let hash: String
    let sizeBytes: Int
}

struct SealCircle: Sendable {
    let owner: String
    let epoch: UInt64
    let key: Data
}
