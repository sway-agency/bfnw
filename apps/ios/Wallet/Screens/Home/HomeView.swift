import SwiftUI

struct HomeView: View {
    enum Sheet: String, Identifiable {
        case send, receive, settings
        var id: String { rawValue }
    }

    @Environment(NodeModel.self) private var model
    @State private var sheet: Sheet?
    @State private var toast: LocalizedStringResource?

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: Spacing.l) {
                    header
                    if model.status.lastFailure != nil {
                        OfflineBanner(lastSync: model.status.lastSync)
                    }
                    AccountCard(balance: model.status.balance, isReady: model.isReady) {
                        sheet = .send
                    } onReceive: {
                        sheet = .receive
                    }
                    ActivitySection(entries: model.activity?.entries ?? [], isReady: model.isReady)
                }
                .padding(Spacing.m)
            }
            .background(Color.canvas.ignoresSafeArea())
            .refreshable { await model.tick(trigger: "pull") }
            .navigationDestination(for: ActivityEntry.self) { entry in
                TransactionDetailView(entryId: entry.id)
            }
            .toast($toast)
        }
        .sheet(item: $sheet) { sheet in
            switch sheet {
            case .send: SendFlow { toast = $0 }
            case .receive: ReceiveSheet()
            case .settings: SettingsView()
            }
        }
    }

    private var header: some View {
        HStack {
            VStack(alignment: .leading, spacing: Spacing.xs) {
                Text("home.greeting \(model.settings.deviceName)")
                    .font(.caption)
                    .foregroundStyle(Color.subtle)
                Text("home.title")
                    .font(.heading)
                    .foregroundStyle(Color.ink)
            }
            Spacer()
            Button { sheet = .settings } label: {
                Avatar(name: model.settings.deviceName)
            }
            .accessibilityLabel(Text("settings.title"))
        }
        .padding(.top, Spacing.s)
    }
}
