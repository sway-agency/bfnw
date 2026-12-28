import SwiftUI

struct SweetRow: View {
    let post: FeedPost
    let onProvenance: () -> Void
    let onReposted: (LocalizedStringResource) -> Void

    var body: some View {
        HStack(alignment: .top, spacing: Spacing.s + Spacing.xs) {
            NavigationLink(value: ProfileRoute(account: post.author)) {
                ProfileAvatar(hash: post.authorAvatar, name: post.handle, size: 40)
            }
            .buttonStyle(.plain)
            VStack(alignment: .leading, spacing: Spacing.s) {
                SweetHeader(post: post, onProvenance: onProvenance)
                Text(post.text)
                    .font(.bodyText)
                    .foregroundStyle(Color.ink)
                    .fixedSize(horizontal: false, vertical: true)
                if let media = post.media {
                    RemoteImage(hash: media)
                        .clipShape(RoundedRectangle(cornerRadius: Radius.field, style: .continuous))
                        .overlay {
                            RoundedRectangle(cornerRadius: Radius.field, style: .continuous)
                                .stroke(Color.hairline, lineWidth: 0.5)
                        }
                }
                PostActions(post: post, onReposted: onReposted)
                    .font(.system(size: 16, weight: .medium))
            }
        }
        .padding(.horizontal, Spacing.m)
        .padding(.vertical, Spacing.s + Spacing.xs)
    }
}
