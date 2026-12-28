import SwiftUI

struct DiscoverView: View {
    @Environment(SocialService.self) private var social
    @State private var query = ""

    var body: some View {
        NavigationStack {
            ScrollView {
                if query.isEmpty { content } else { SearchResults(query: query) }
            }
            .background(Color.canvas.ignoresSafeArea())
            .searchable(text: $query, prompt: Text("discover.search"))
            .textInputAutocapitalization(.never)
            .autocorrectionDisabled()
            .refreshable { await load() }
            .navigationTitle("discover.title")
            .navigationBarTitleDisplayMode(.inline)
            .socialDestinations()
        }
        .task(id: social.followChanges) { await load() }
    }

    private var content: some View {
        VStack(alignment: .leading, spacing: Spacing.s) {
            if social.hasLoaded {
                PostGrid(posts: social.feed.filter { $0.kind != .sweet })
            } else {
                SkeletonRows(count: 4).padding(Spacing.m)
            }
        }
    }

    private func load() async {
        await social.refresh()
    }
}
