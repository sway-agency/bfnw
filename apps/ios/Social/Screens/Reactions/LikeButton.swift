import SwiftUI

struct LikeButton: View {
    @Environment(SocialService.self) private var social
    let post: FeedPost
    var vertical = false

    var body: some View {
        let state = social.likeState(of: post)
        Button { Task { await social.toggleLike(post) } } label: {
            ReactionLabel(
                icon: state.liked ? .heartFill : .heart,
                count: state.count,
                vertical: vertical
            )
            .foregroundStyle(state.liked ? Color.red : (vertical ? Color.white : Color.ink))
            .symbolEffect(.bounce, value: state.liked)
        }
        .buttonStyle(.plain)
        .sensoryFeedback(.impact(weight: .light), trigger: state.liked)
        .accessibilityLabel(Text(state.liked ? "post.unlike" : "post.like"))
    }
}
