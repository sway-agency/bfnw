import SwiftUI

struct NodeSection: View {
    @Environment(NodeModel.self) private var model

    var body: some View {
        Section {
            LabeledContent("node.height", value: "\(model.status.localHeight) / \(model.status.serverHeight)")
            LabeledContent("node.attestations", value: "\(model.status.attestationsCounted) / \(model.status.attestationsSent)")
            LabeledContent("node.telemetry", value: model.status.pendingTelemetryBytes.formatted(.byteCount(style: .file)))
            if let lastSync = model.status.lastSync {
                LabeledContent("node.lastSync") {
                    Text(lastSync, style: .relative)
                }
            }
            if let failure = model.status.lastFailure {
                Text(failure)
                    .font(.footnote)
                    .foregroundStyle(.red)
            }
            if let engine = model.engine {
                LabeledContent("node.device", value: engine.identity.account.shortHex)
                    .monospaced()
                LabeledContent("node.chip", value: engine.identity.validator.isHardwareBacked ? String(localized: "yes") : String(localized: "no"))
            }
        } header: {
            Text("node.header")
        } footer: {
            Text("node.footer")
        }
        .monospacedDigit()
    }
}
