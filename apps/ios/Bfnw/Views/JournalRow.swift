import SwiftUI

struct JournalRow: View {
    let run: BenchmarkRun

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(run.trigger == .background ? "journal.trigger.background" : "journal.trigger.foreground")
                    .font(.headline)
                Spacer()
                Text(run.date, format: .dateTime.day().month().hour().minute())
                    .foregroundStyle(.secondary)
            }
            Text("journal.row \(run.validSignatures) \(run.signatures) \(run.milliseconds)")
                .monospacedDigit()
            batteryText
                .font(.footnote)
                .foregroundStyle(.secondary)
        }
    }

    @ViewBuilder
    private var batteryText: some View {
        if let start = run.batteryStart, let end = run.batteryEnd {
            Text("journal.battery \(start) \(end)")
        } else {
            Text("journal.battery.unknown")
        }
    }
}
