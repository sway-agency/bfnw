import Foundation

@MainActor
enum TelemetryUploader {
    private static let batchSize = 500
    private static let maxBatches = 20

    static func flush(_ client: NetworkClient, deviceId: String) async {
        var sent = 0
        var stored = 0
        var duplicates = 0
        var batches = 0
        do {
            for _ in 0..<maxBatches {
                let (events, end) = Telemetry.store.unsent(limit: batchSize)
                if events.isEmpty { break }
                let (response, _): (TelemetryResponse, RequestStats) = try await client.post(
                    "/v0/telemetry", TelemetryBatch(deviceId: deviceId, events: events)
                )
                Telemetry.store.markSent(upTo: end)
                batches += 1
                sent += events.count
                stored += response.stored
                duplicates += response.duplicates
            }
        } catch {
            Telemetry.error("telemetry_flush", error)
        }
        Telemetry.record("telemetry_flush", [
            "batches": .number(batches),
            "events": .number(sent),
            "stored": .number(stored),
            "duplicates": .number(duplicates),
            "pending_bytes": .number(Telemetry.store.pendingBytes),
        ])
    }
}
