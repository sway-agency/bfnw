import Foundation

struct BenchmarkRun: Codable, Identifiable, Sendable {
    enum Trigger: String, Codable, Sendable {
        case foreground
        case background
    }

    let date: Date
    let trigger: Trigger
    let signatures: Int
    let validSignatures: Int
    let milliseconds: Int
    let batteryStart: Int?
    let batteryEnd: Int?
    let isCharging: Bool

    var id: Date { date }
}

extension BenchmarkRun {
    var telemetry: [String: JSONValue] {
        [
            "trigger": .string(trigger.rawValue),
            "signatures": .number(signatures),
            "valid": .number(validSignatures),
            "milliseconds": .number(milliseconds),
            "battery_start": batteryStart.map(JSONValue.number) ?? .null,
            "battery_end": batteryEnd.map(JSONValue.number) ?? .null,
            "charging": .bool(isCharging),
        ]
    }
}
