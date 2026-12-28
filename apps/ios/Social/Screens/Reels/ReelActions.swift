import SwiftUI

struct ReelActions: View {
    @Environment(SocialService.self) private var social
    let post: FeedPost
    let onComments: () -> Void

    var body: some View {
        VStack(spacing: Spacing.m + Spacing.xs) {
            LikeButton(post: post, vertical: true)
            CommentButton(post: post, vertical: true, action: onComments)
            if let link = social.publicLink(for: post) {
                ShareLink(item: link) {
                    Icon.send.image(size: ReactionLabel.reelSize)
                        .foregroundStyle(.white)
                        .frame(width: 48)
                        .shadow(color: .black.opacity(0.35), radius: 3, y: 1)
                }
                .accessibilityLabel(Text("post.share"))
            }
        }
    }
}
