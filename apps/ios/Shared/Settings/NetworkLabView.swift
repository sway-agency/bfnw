import SwiftUI

struct NetworkLabView: View {
    var body: some View {
        List {
            NodeSection()
            SettingsSection()
            BenchmarkSection()
            JournalSection()
        }
        .navigationTitle("lab.title")
        .navigationBarTitleDisplayMode(.inline)
    }
}
