import SwiftUI

struct ProfileHeader: View {
    @Environment(SocialService.self) private var social
    @State private var editing = false
    let profile: Profile?
    let account: String
    let fallbackName: String
    let isMine: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.s + Spacing.xs) {
            HStack(spacing: Spacing.l) {
                ProfileAvatar(hash: profile?.avatar, name: profile?.displayName ?? fallbackName, size: 84)
                if profile?.open ?? true {
                    stats
                } else {
                    Label("profile.private", systemImage: "lock.fill")
                        .font(.callout.weight(.semibold))
                        .foregroundStyle(Color.subtle)
                        .frame(maxWidth: .infinity)
                }
            }
            ProfileIdentity(profile: profile, account: account, fallbackName: fallbackName)
            if isMine {
                Button { editing = true } label: {
                    Text("profile.edit")
                        .font(.satoshi(15, .bold, relativeTo: .callout))
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 8)
                        .foregroundStyle(Color.ink)
                        .background(Color.surface, in: Capsule())
                        .overlay { Capsule().stroke(Color.hairline, lineWidth: 1) }
                }
                .buttonStyle(PressStyle())
            } else {
                FollowButton(account: account, initialState: profile?.followState ?? .none, isPrivate: profile?.private ?? false)
            }
        }
        .padding(.horizontal, Spacing.m)
        .padding(.top, Spacing.s)
        .sheet(isPresented: $editing) { EditProfileView() }
    }

    private var stats: some View {
        HStack(spacing: 0) {
            ProfileStat(value: profile?.posts ?? 0, label: "profile.stat.posts")
            NavigationLink(value: FollowListRoute(account: account, list: .followers)) {
                ProfileStat(value: followers, label: "profile.stat.followers")
            }
            NavigationLink(value: FollowListRoute(account: account, list: .following)) {
                ProfileStat(value: profile?.following ?? 0, label: "profile.stat.following")
            }
        }
        .buttonStyle(.plain)
    }

    private var followers: Int {
        guard let profile, let count = profile.followers else { return 0 }
        let now = social.followState(of: account, default: profile.followState) == .following
        let before = profile.followState == .following
        return count + (now ? 1 : 0) - (before ? 1 : 0)
    }
}
