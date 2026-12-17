import Foundation

struct SyncReport: Sendable {
    var applied = 0
    var votesSent = 0
    var votesCounted = 0
    var serverHeight: UInt64 = 0
    var failure: String?

    var telemetry: [String: JSONValue] {
        [
            "applied": .number(applied),
            "votes_sent": .number(votesSent),
            "votes_counted": .number(votesCounted),
            "server_height": .number(serverHeight),
            "failure": .optional(failure),
        ]
    }
}
