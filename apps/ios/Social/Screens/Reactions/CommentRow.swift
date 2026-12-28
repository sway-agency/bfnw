import SwiftUI

struct CommentRow: View {
    let comment: FeedPost

    var body: some View {
        HStack(alignment: .top, spacing: Spacing.s + Spacing.xs) {
            NavigationLink(value: ProfileRoute(account: comment.author)) {
                ProfileAvatar(hash: comment.authorAvatar, name: comment.handle, size: 34)
            }
            .buttonStyle(.plain)
            VStack(alignment: .leading, spacing: 2) {
                HStack(spacing: Spacing.xs) {
                    Text(comment.handle).font(.caption.weight(.bold)).foregroundStyle(Color.ink)
                    SignedBadge(isInscribed: comment.isInscribed)
                    Text(ShortAge.text(since: comment.date))
                        .font(.micro)
                        .foregroundStyle(Color.muted)
                }
                Text(comment.text)
                    .font(.callout)
                    .foregroundStyle(Color.ink)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 0)
        }
        .padding(.vertical, Spacing.s)
    }
}
