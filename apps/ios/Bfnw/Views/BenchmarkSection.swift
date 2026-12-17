import SwiftUI

struct BenchmarkSection: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Section {
            Button("benchmark.run \(Int(Benchmark.signatureCount))") {
                Task { await model.runBenchmark() }
            }
            .disabled(model.isWorking)
            Button("benchmark.schedule") {
                model.scheduleBackgroundRun()
            }
        } header: {
            Text("benchmark.header")
        } footer: {
            Text("benchmark.footer")
        }
    }
}
