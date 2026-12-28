import Foundation

struct NodeStatus {
    var localHeight: UInt64 = 0
    var serverHeight: UInt64 = 0
    var balance: UInt64 = 0
    var attestationsSent = 0
    var attestationsCounted = 0
    var lastSync: Date?
    var lastFailure: String?
    var pendingTelemetryBytes: UInt64 = 0

    @MainActor
    mutating func record(_ report: SyncReport, engine: NodeEngine) {
        localHeight = engine.localHeight
        serverHeight = max(report.serverHeight, localHeight)
        balance = engine.balance()
        attestationsSent += report.attestationsSent
        attestationsCounted += report.attestationsCounted
        lastFailure = report.failure
        if report.failure == nil { lastSync = .now }
    }
}
