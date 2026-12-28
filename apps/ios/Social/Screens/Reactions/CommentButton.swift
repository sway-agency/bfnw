import SwiftUI

struct CommentButton: View {
    @Environment(SocialService.self) private var social
    let post: FeedPost
    var vertical = false
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            ReactionLabel(icon: .comment, count: social.commentCount(of: post), vertical: vertical)
                .foregroundStyle(vertical ? Color.white : Color.ink)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text("post.comments"))
    }
}
