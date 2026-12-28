import SwiftUI

struct ProfileRow: View {
    let profile: Profile

    var body: some View {
        HStack(spacing: Spacing.m) {
            NavigationLink(value: ProfileRoute(account: profile.account)) {
                HStack(spacing: Spacing.m) {
                    ProfileAvatar(hash: profile.avatar, name: profile.displayName, size: 44)
                    VStack(alignment: .leading, spacing: 2) {
                        ProfileName(name: profile.displayName, isPrivate: profile.private)
                        ProfileSummary(profile: profile)
                            .font(.caption)
                            .foregroundStyle(Color.muted)
                    }
                    Spacer(minLength: 0)
                }
            }
            .buttonStyle(.plain)
            FollowButton(account: profile.account, initialState: profile.followState, isPrivate: profile.private, compact: true)
        }
        .padding(.vertical, Spacing.xs)
    }
}
