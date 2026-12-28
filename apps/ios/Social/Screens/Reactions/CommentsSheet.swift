import SwiftUI

struct CommentsSheet: View {
    @Environment(SocialService.self) private var social
    @State private var comments: [FeedPost]?
    let post: FeedPost

    var body: some View {
        NavigationStack {
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 0) {
                    if let comments, comments.isEmpty {
                        EmptyState(title: "comments.empty.title", message: "comments.empty.message")
                            .padding(.top, Spacing.xl)
                    } else if let comments {
                        ForEach(comments) { CommentRow(comment: $0) }
                    } else {
                        SkeletonRows(count: 3)
                    }
                }
                .padding(.horizontal, Spacing.m)
            }
            .defaultScrollAnchor(.bottom)
            .safeAreaInset(edge: .bottom) {
                CommentComposer(post: post) { await load() }
            }
            .background(Color.canvas.ignoresSafeArea())
            .navigationTitle("post.comments")
            .navigationBarTitleDisplayMode(.inline)
            .socialDestinations()
        }
        .presentationDetents([.medium, .large])
        .presentationDragIndicator(.visible)
        .task { await load() }
    }

    private func load() async {
        comments = await social.comments(of: post) ?? comments ?? []
    }
}
