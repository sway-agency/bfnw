import SwiftUI

struct PostRow: View {
    let post: FeedPost
    let onProvenance: () -> Void
    let onReposted: (LocalizedStringResource) -> Void

    var body: some View {
        if post.kind == .sweet {
            SweetRow(post: post, onProvenance: onProvenance, onReposted: onReposted)
        } else {
            VStack(alignment: .leading, spacing: Spacing.s) {
                if post.isRepost {
                    Label("post.repost", systemImage: "arrow.2.squarepath")
                        .font(.micro)
                        .foregroundStyle(Color.muted)
                        .padding(.horizontal, Spacing.m)
                }
                PostHeader(post: post, onProvenance: onProvenance)
                    .padding(.horizontal, Spacing.m)
                PostContentView(post: post)
                PostActions(post: post, onReposted: onReposted)
                    .font(.system(size: 20, weight: .medium))
                    .padding(.horizontal, Spacing.m)
                PostFooter(post: post)
                    .padding(.horizontal, Spacing.m)
            }
            .padding(.vertical, Spacing.m)
        }
    }
}
