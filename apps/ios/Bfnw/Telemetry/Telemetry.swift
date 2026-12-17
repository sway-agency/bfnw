import Foundation

@MainActor
enum Telemetry {
    static let launchId = UUID().uuidString.lowercased()
    static let store = TelemetryStore()
    private static var sequence: Int64 = 0

    static func record(_ kind: String, _ data: [String: JSONValue] = [:]) {
        sequence += 1
        let payload: [String: JSONValue] = [
            "seq": .int(sequence),
            "launch_id": .string(launchId),
            "context": .object(DeviceContext.dynamic()),
            "data": .object(data),
        ]
        store.append(TelemetryEvent(
            eventId: "\(launchId)-\(sequence)",
            kind: kind,
            deviceTsMs: Clock.nowMs,
            payload: .object(payload)
        ))
    }

    static func error(_ step: String, _ error: Error) {
        record("error", ["step": .string(step), "error": .string(String(describing: error))])
    }
}
