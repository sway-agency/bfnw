import SwiftUI

struct BenchmarkSection: View {
    @Environment(NodeModel.self) private var model

    var body: some View {
        Section {
            Button("benchmark.run \(Int(Benchmark.signatureCount))") {
                Task { await model.runBenchmark() }
            }
            .disabled(model.isWorking)
        } header: {
            Text("benchmark.header")
        } footer: {
            Text("benchmark.footer")
        }
    }
}
