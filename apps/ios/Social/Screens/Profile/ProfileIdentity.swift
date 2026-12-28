import SwiftUI

struct ProfileIdentity: View {
    let profile: Profile?
    let account: String
    let fallbackName: String

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            if let name = profile?.name ?? (profile == nil ? fallbackName : nil) {
                HStack(spacing: Spacing.xs) {
                    Text(name).font(.callout.weight(.bold)).foregroundStyle(Color.ink)
                    SignedBadge(isInscribed: true)
                }
            }
            HStack(spacing: Spacing.s) {
                if let username = profile?.username {
                    Text("@\(username)").font(.callout).foregroundStyle(Color.subtle)
                }
                Text("\u{2026}\(profile?.shortAddress ?? String(account.suffix(6)))")
                    .font(.micro.monospaced())
                    .foregroundStyle(Color.muted)
            }
            if let bio = profile?.bio, !bio.isEmpty {
                Text(bio)
                    .font(.callout)
                    .foregroundStyle(Color.ink)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, 2)
            }
        }
    }
}
