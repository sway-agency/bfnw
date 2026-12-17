import SwiftUI

struct WalletSection: View {
    @Environment(NodeModel.self) private var model
    @State private var recipient: PeerDevice?
    @State private var units: UInt64 = 10

    var body: some View {
        Section {
            LabeledContent("wallet.balance", value: "\(model.status.balance)")
                .monospacedDigit()
            Picker("wallet.recipient", selection: $recipient) {
                Text("wallet.recipient.none").tag(PeerDevice?.none)
                ForEach(model.peers) { peer in
                    Text(peer.name ?? peer.deviceId.prefix(8).description).tag(Optional(peer))
                }
            }
            Stepper("units \(units)", value: $units, in: 1...1_000, step: 10)
            Button("wallet.send") {
                guard let recipient else { return }
                Task { await model.send(units, to: recipient) }
            }
            .disabled(recipient == nil || model.isWorking)
        } header: {
            Text("wallet.header")
        } footer: {
            Text("wallet.footer")
        }
        .task(id: model.status.lastSync) { await model.refreshPeers() }
    }
}
