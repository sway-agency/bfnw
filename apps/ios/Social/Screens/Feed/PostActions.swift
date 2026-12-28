import SwiftUI

struct PostActions: View {
    @Environment(SocialService.self) private var social
    @State private var isReposting = false
    @State private var showsComments = false
    let post: FeedPost
    let onReposted: (LocalizedStringResource) -> Void

    var body: some View {
        HStack(spacing: Spacing.l) {
            LikeButton(post: post)
            CommentButton(post: post) { showsComments = true }
            if !post.sealed {
                Button { Task { await repost() } } label: {
                    ReactionLabel(icon: .repost, count: post.reposts)
                }
                .disabled(isReposting)
                .accessibilityLabel(Text("post.repost.action"))
            }
            if !post.sealed, let link = social.publicLink(for: post) {
                ShareLink(item: link) { Icon.send.image(size: ReactionLabel.inlineSize) }
                    .accessibilityLabel(Text("post.share"))
            }
            Spacer()
            if post.isCaptured && post.kind != .sweet {
                Label("post.captured", systemImage: "camera.fill")
                    .font(.micro)
                    .foregroundStyle(Color.subtle)
            }
        }
        .foregroundStyle(Color.ink)
        .buttonStyle(.plain)
        .sensoryFeedback(.success, trigger: isReposting) { old, new in old && !new }
        .sheet(isPresented: $showsComments) { CommentsSheet(post: post) }
    }

    private func repost() async {
        isReposting = true
        defer { isReposting = false }
        do {
            _ = try await social.repost(post)
            onReposted("post.reposted")
        } catch {
            onReposted("post.repost.failed")
        }
    }
}
