import SwiftUI

struct JournalSection: View {
    @Environment(NodeModel.self) private var model

    var body: some View {
        Section("journal.header") {
            if model.journal.runs.isEmpty {
                Text("journal.empty")
                    .foregroundStyle(.secondary)
            }
            ForEach(model.journal.runs) { run in
                JournalRow(run: run)
            }
        }
    }
}
