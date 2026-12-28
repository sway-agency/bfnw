import Foundation

struct SyncReport: Sendable {
    var applied = 0
    var attestationsSent = 0
    var attestationsCounted = 0
    var staleSkipped = 0
    var attestationsDeclined = 0
    var serverHeight: UInt64 = 0
    var failure: String?

    var telemetry: [String: JSONValue] {
        [
            "applied": .number(applied),
            "attestations_sent": .number(attestationsSent),
            "attestations_counted": .number(attestationsCounted),
            "stale_attestations_skipped": .number(staleSkipped),
            "attestations_declined": .number(attestationsDeclined),
            "server_height": .number(serverHeight),
            "failure": .optional(failure),
        ]
    }
}
