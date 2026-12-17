import SwiftUI

struct HomeView: View {
    @Environment(AppModel.self) private var model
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
                DeviceSection()
                TransferSection()
                BenchmarkSection()
                JournalSection()
            }
            .navigationTitle("app.title")
        }
        .task { model.start() }
        .onChange(of: scenePhase) { _, phase in
            if phase == .active { model.journal.reload() }
        }
    }
}
