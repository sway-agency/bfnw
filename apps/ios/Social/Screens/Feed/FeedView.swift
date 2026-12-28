import SwiftUI

struct FeedView: View {
    @Environment(NodeModel.self) private var model
    @Environment(SocialService.self) private var social
    @State private var provenance: FeedPost?
    @State private var toast: LocalizedStringResource?
    @State private var addingStory = false
    @State private var scrolled: CGFloat = 0

    private var logoHeight: CGFloat {
        let shrink = Wordmark.fullHeight - Wordmark.compactHeight
        return Wordmark.fullHeight - min(max(scrolled, 0), shrink * 3) / 3
    }

    var body: some View {
        NavigationStack {
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 0) {
                    StoriesBar { addingStory = true }
                    Divider().overlay(Color.hairline)
                    content
                }
            }
            .onScrollGeometryChange(for: CGFloat.self) { geometry in
                geometry.contentOffset.y + geometry.contentInsets.top
            } action: { _, offset in
                scrolled = offset
            }
            .safeAreaInset(edge: .top, spacing: 0) {
                Wordmark(height: logoHeight)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, Spacing.l)
                    .padding(.vertical, Spacing.s)
                    .background(Color.canvas)
            }
            .background(Color.canvas.ignoresSafeArea())
            .refreshable { await load() }
            .toolbar(.hidden, for: .navigationBar)
            .socialDestinations()
            .toast($toast)
        }
        .sheet(item: $provenance) { ProvenanceSheet(post: $0) }
        .sheet(isPresented: $addingStory) { ComposeSheet(kind: .story) { toast = $0 } }
        .task(id: social.followChanges) { await load() }
    }

    @ViewBuilder
    private var content: some View {
        if social.loadFailed {
            OfflineBanner(lastSync: model.status.lastSync)
                .padding(Spacing.m)
        }
        if !social.hasLoaded {
            SkeletonRows(count: 4).padding(Spacing.m)
        } else if social.followsSomeone {
            posts(social.followingFeed)
        } else {
            Text("feed.forYou")
                .font(.callout.weight(.bold))
                .padding(.horizontal, Spacing.m)
                .padding(.top, Spacing.m)
            if social.feed.isEmpty {
                EmptyState(title: "feed.empty.title", message: "feed.empty.message")
            } else {
                posts(social.feed)
            }
        }
    }

    private func posts(_ posts: [FeedPost]) -> some View {
        ForEach(posts) { post in
            PostRow(post: post) { provenance = post } onReposted: { toast = $0 }
            Divider().overlay(Color.hairline)
        }
    }

    private func load() async {
        await social.refresh()
    }
}
