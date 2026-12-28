import SwiftUI

struct ReelCaption: View {
    @State private var expanded = false
    let post: FeedPost

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.s) {
            HStack(spacing: Spacing.s) {
                NavigationLink(value: ProfileRoute(account: post.author)) {
                    HStack(spacing: Spacing.s) {
                        ProfileAvatar(hash: post.authorAvatar, name: post.handle, size: 34)
                        Text(post.handle).font(.callout.weight(.bold))
                        SignedBadge(isInscribed: post.isInscribed)
                    }
                }
                .buttonStyle(.plain)
                FollowButton(account: post.author, initialState: .none, isPrivate: post.authorPrivate, compact: true)
            }
            if !post.text.isEmpty {
                Text(post.text)
                    .font(.callout)
                    .lineLimit(expanded ? 8 : 2)
                    .onTapGesture { withAnimation(Motion.springSnap) { expanded.toggle() } }
            }
            if post.isCaptured {
                Label("post.captured", systemImage: "camera.fill").font(.micro).opacity(0.8)
            }
        }
        .foregroundStyle(.white)
        .shadow(color: .black.opacity(0.4), radius: 3)
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
