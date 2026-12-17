import Foundation

struct RegisterRequest: Encodable {
    let name: String
    let walletKey: String
    let validatorKey: String
    let model: String
    let osVersion: String
    let appVersion: String
    let metadata: JSONValue
}

struct RegisterResponse: Decodable {
    let deviceId: String
    let account: String
    let serverKey: String
    let newDevice: Bool
    let faucetUnits: UInt64
}

struct BlocksResponse: Decodable {
    let nextHeight: UInt64
    let blocks: [BlockView]
}

struct BlockView: Decodable {
    let height: UInt64
    let bytes: String
    let committee: [String]
    let quorum: UInt64
    let proposedAtMs: Int64
    let finalizedAtMs: Int64?
}

struct VoteRequest: Encodable {
    let deviceId: String
    let height: UInt64
    let signature: String
}

struct VoteResponse: Decodable {
    let outcome: String
    let blockFinalized: Bool
    let finalizedNow: Bool
    let latencyMs: Int64?
    let verifyUs: Int64
}

struct TransactionRequest: Encodable {
    let transaction: String
    let deviceId: String
}

struct TransactionResponse: Decodable {
    let hash: String
    let status: String
    let reason: String?
    let checkUs: Int64
}

struct PeerDevice: Decodable, Identifiable, Hashable {
    let deviceId: String
    let name: String?
    let account: String
    let model: String?
    let lastSeenMs: Int64?

    var id: String { deviceId }
}

struct TelemetryBatch: Encodable {
    let deviceId: String
    let events: [TelemetryEvent]
}

struct TelemetryResponse: Decodable {
    let stored: Int
    let duplicates: Int
}

struct ServerFailure: Decodable {
    let error: String
}
