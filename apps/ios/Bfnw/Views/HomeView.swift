import SwiftUI

struct HomeView: View {
    @Environment(NodeModel.self) private var model
    @Environment(\.scenePhase) private var scenePhase

    var body: some View {
        NavigationStack {
            List {
                if let notice = model.notice {
                    Section {
                        Text(notice)
                            .foregroundStyle(.secondary)
                    }
                }
                NodeSection()
                WalletSection()
                SettingsSection()
                BenchmarkSection()
                JournalSection()
            }
            .navigationTitle("app.title")
        }
        .task {
            await model.start()
            model.resume()
        }
        .onChange(of: scenePhase) { _, phase in
            handle(phase)
        }
    }

    private func handle(_ phase: ScenePhase) {
        Telemetry.record("scene_phase", ["phase": .string(String(describing: phase))])
        switch phase {
        case .active:
            model.journal.reload()
            model.resume()
        case .background:
            model.pause()
            BackgroundNode.onEnterBackground(model)
        default:
            break
        }
    }
}
