import Foundation

struct TelemetryEvent: Codable, Sendable {
    let eventId: String
    let kind: String
    let deviceTsMs: Int64
    let payload: JSONValue
}
