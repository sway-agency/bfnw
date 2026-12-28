import SwiftUI

struct SettingsView<Extra: View>: View {
    @Environment(NodeModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    var account: String?
    @ViewBuilder var extra: Extra

    var body: some View {
        @Bindable var model = model
        NavigationStack {
            List {
                Section {
                    HStack(spacing: Spacing.m) {
                        Avatar(name: model.settings.deviceName, size: 56)
                        VStack(alignment: .leading, spacing: Spacing.xs) {
                            Text(model.settings.deviceName).font(.headline)
                            if let shown = account ?? model.engine?.identity.account.hex {
                                AddressText(address: shown)
                            }
                        }
                    }
                }
                extra
                Section {
                    Toggle("settings.participates", isOn: $model.settings.participates)
                        .onChange(of: model.settings.participates) { model.saveSettings() }
                    LabeledContent("settings.attestations", value: model.status.attestationsCounted.formatted())
                    LabeledContent("settings.rewards", value: (model.activity?.rewardsTotal ?? 0).formatted())
                } header: {
                    Text("settings.network")
                } footer: {
                    Text("settings.participates.footer")
                }
                Section {
                    NavigationLink("settings.lab") { NetworkLabView() }
                } footer: {
                    Text("settings.version \(Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "")")
                }
            }
            .font(.bodyText)
            .navigationTitle("settings.title")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("common.close") { dismiss() }
                }
            }
        }
    }
}

extension SettingsView where Extra == EmptyView {
    init() {
        self.init(account: nil) { EmptyView() }
    }
}
