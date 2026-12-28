import SwiftUI

struct RequestRow: View {
    let profile: Profile
    let onDecide: (Bool) -> Void

    var body: some View {
        HStack(spacing: Spacing.s) {
            ProfileAvatar(hash: profile.avatar, name: profile.displayName, size: 44)
            ProfileName(name: profile.displayName, isPrivate: profile.private)
            Spacer(minLength: 0)
            Button("requests.accept") { onDecide(true) }
                .font(.satoshi(13, .bold, relativeTo: .callout))
                .padding(.horizontal, Spacing.m)
                .padding(.vertical, 6)
                .foregroundStyle(Color.onInk)
                .background(Color.ink, in: Capsule())
            Button("requests.decline") { onDecide(false) }
                .font(.satoshi(13, .bold, relativeTo: .callout))
                .padding(.horizontal, Spacing.m)
                .padding(.vertical, 6)
                .foregroundStyle(Color.ink)
                .background(Color.surface, in: Capsule())
                .overlay { Capsule().stroke(Color.hairline, lineWidth: 1) }
        }
        .buttonStyle(PressStyle())
        .padding(.vertical, Spacing.xs)
    }
}
