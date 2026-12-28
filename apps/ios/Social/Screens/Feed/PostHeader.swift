import SwiftUI

struct PostHeader: View {
    @Environment(SocialService.self) private var social
    let post: FeedPost
    let onProvenance: () -> Void

    var body: some View {
        HStack(spacing: Spacing.s) {
            NavigationLink(value: ProfileRoute(account: post.author)) {
                HStack(spacing: Spacing.s) {
                    ProfileAvatar(hash: post.authorAvatar, name: post.handle, size: 34)
                    VStack(alignment: .leading, spacing: 1) {
                        HStack(spacing: Spacing.xs) {
                            Text(post.handle)
                                .font(.callout.weight(.bold))
                                .foregroundStyle(Color.ink)
                            SignedBadge(isInscribed: post.isInscribed)
                        }
                        Text(ShortAge.text(since: post.date))
                            .font(.micro)
                            .foregroundStyle(Color.muted)
                    }
                }
            }
            .buttonStyle(.plain)
            Spacer(minLength: Spacing.s)
            Menu {
                Button("post.provenance", systemImage: "checkmark.seal", action: onProvenance)
                if let link = social.publicLink(for: post) {
                    ShareLink(item: link) { Label("post.share", systemImage: "link") }
                }
            } label: {
                Icon.more.image(size: 22)
                    .foregroundStyle(Color.ink)
                    .frame(width: 32, height: 32)
                    .contentShape(Rectangle())
            }
            .accessibilityLabel(Text("post.more"))
        }
    }
}
