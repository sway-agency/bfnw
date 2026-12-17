import SwiftUI

struct SettingsSection: View {
    @Environment(NodeModel.self) private var model

    var body: some View {
        @Bindable var model = model
        Section {
            TextField("settings.server", text: $model.settings.serverURL)
                .keyboardType(.URL)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
            SecureField("settings.networkKey", text: $model.settings.networkKey)
            TextField("settings.name", text: $model.settings.deviceName)
            Button("settings.save") { model.saveSettings() }
                .disabled(!model.settings.isComplete)
            ShareLink(item: Telemetry.store.archiveDirectory) {
                Text("settings.export")
            }
        } header: {
            Text("settings.header")
        } footer: {
            Text("settings.footer")
        }
    }
}
