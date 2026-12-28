import Foundation
import UIKit

enum Benchmark {
    static let signatureCount: UInt32 = 500

    @MainActor
    static func run(trigger: BenchmarkRun.Trigger) async throws -> BenchmarkRun {
        let start = BatteryReading.current()
        let measure = try await Task.detached(priority: .utility) {
            try verifyBatch()
        }.value
        let end = BatteryReading.current()
        return BenchmarkRun(
            date: .now,
            trigger: trigger,
            signatures: Int(signatureCount),
            validSignatures: Int(measure.valid),
            milliseconds: Int(measure.duration / .milliseconds(1)),
            batteryStart: start.percent,
            batteryEnd: end.percent,
            isCharging: end.isCharging
        )
    }

    private static func verifyBatch() throws -> (valid: UInt32, duration: Duration) {
        let batch = try SignatureBatch.generate(count: signatureCount)
        var valid: UInt32 = 0
        let duration = ContinuousClock().measure {
            valid = batch.verifyAll()
        }
        return (valid, duration)
    }
}

struct BatteryReading {
    let percent: Int?
    let isCharging: Bool

    @MainActor
    static func current() -> BatteryReading {
        let device = UIDevice.current
        device.isBatteryMonitoringEnabled = true
        let level = device.batteryLevel
        return BatteryReading(
            percent: level < 0 ? nil : Int((level * 100).rounded()),
            isCharging: device.batteryState == .charging || device.batteryState == .full
        )
    }
}
