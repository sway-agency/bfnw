import SwiftUI

struct SearchResults: View {
    private static let debounce = Duration.milliseconds(300)

    @Environment(SocialService.self) private var social
    @State private var results: [Profile]?
    let query: String

    var body: some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            if let results, results.isEmpty {
                Label("discover.search.empty", systemImage: "magnifyingglass")
                    .font(.callout)
                    .foregroundStyle(Color.subtle)
                    .padding(Spacing.l)
            } else if let results {
                ForEach(results, id: \.account) { ProfileRow(profile: $0) }
            } else {
                SkeletonRows(count: 3)
            }
        }
        .padding(.horizontal, Spacing.m)
        .task(id: query) { await search() }
    }

    private func search() async {
        try? await Task.sleep(for: Self.debounce)
        guard !Task.isCancelled else { return }
        let found = await social.search(query)
        guard !Task.isCancelled else { return }
        results = found
    }
}
