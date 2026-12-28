import SwiftUI

struct ProfilePosts: View {
    @State private var provenance: FeedPost?
    @State private var toast: LocalizedStringResource?
    let tab: ProfileTab
    let posts: [FeedPost]
    let isMine: Bool

    var body: some View {
        Group {
            if posts.isEmpty {
                EmptyState(title: empty, message: isMine ? "profile.empty.mine" : "profile.empty.other")
            } else {
                switch tab {
                case .grid: PostGrid(posts: posts)
                case .videos: PostGrid(posts: posts, aspectRatio: 9 / 16)
                case .sweets: sweets
                }
            }
        }
        .sheet(item: $provenance) { ProvenanceSheet(post: $0) }
        .toast($toast)
    }

    private var sweets: some View {
        LazyVStack(spacing: 0) {
            ForEach(posts) { post in
                SweetRow(post: post) { provenance = post } onReposted: { toast = $0 }
                Divider().overlay(Color.hairline)
            }
        }
    }

    private var empty: LocalizedStringKey {
        switch tab {
        case .grid: "profile.empty.title"
        case .videos: "profile.empty.videos"
        case .sweets: "profile.empty.sweets"
        }
    }
}
