import SwiftUI

struct PostFooter: View {
    let post: FeedPost

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.xs) {
            ReactionSummary(post: post)
            if !post.text.isEmpty {
                Text("\(Text(post.handle).bold()) \(post.text)")
                    .font(.callout)
                    .foregroundStyle(Color.ink)
            }
            Text(post.blockHeight.map { "post.inscribed \($0.formatted())" } ?? "post.inscribing")
                .font(.micro)
                .foregroundStyle(Color.muted)
        }
    }
}
