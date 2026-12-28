import SwiftUI

struct SweetHeader: View {
    @Environment(SocialService.self) private var social
    let post: FeedPost
    let onProvenance: () -> Void

    var body: some View {
        HStack(spacing: Spacing.xs) {
            Text(post.authorName ?? post.handle)
                .font(.callout.weight(.bold))
                .foregroundStyle(Color.ink)
                .lineLimit(1)
            if let username = post.authorUsername {
                Text("@\(username)").font(.micro).foregroundStyle(Color.muted).lineLimit(1)
            }
            SignedBadge(isInscribed: post.isInscribed)
            Text(ShortAge.text(since: post.date))
                .font(.micro)
                .foregroundStyle(Color.muted)
                .lineLimit(1)
            Spacer(minLength: Spacing.s)
            Button(action: onProvenance) {
                Icon.more.image(size: 22)
                    .foregroundStyle(Color.muted)
                    .frame(width: 28, height: 20)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(Text("post.provenance"))
        }
    }
}
