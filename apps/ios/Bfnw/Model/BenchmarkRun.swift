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
