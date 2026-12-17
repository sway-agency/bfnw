import SwiftUI

struct TransferSection: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Section {
            LabeledContent("transfer.balance") {
                Text("units \(Int(clamping: model.balance))")
                    .monospacedDigit()
            }
            LabeledContent("transfer.recipient") {
                Text("units \(Int(clamping: model.recipientBalance))")
                    .monospacedDigit()
            }
            Button("transfer.send \(Int(clamping: AppModel.transferUnits))") {
                Task { await model.sendDemoTransfer() }
            }
            .disabled(model.isWorking || model.deviceKey == nil)
        } header: {
            Text("transfer.header")
        } footer: {
            Text("transfer.footer")
        }
    }
}
