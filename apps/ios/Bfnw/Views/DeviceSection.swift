import SwiftUI

struct DeviceSection: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Section {
            LabeledContent("device.chip") {
                Text(model.deviceKey?.isHardwareBacked == true ? "device.chip.yes" : "device.chip.no")
            }
            LabeledContent("device.account") {
                Text(model.deviceAccount.shortHex)
                    .font(.body.monospaced())
                    .textSelection(.enabled)
            }
        } header: {
            Text("device.header")
        } footer: {
            Text("device.footer")
        }
    }
}
