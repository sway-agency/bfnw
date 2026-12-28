import SwiftUI

struct LockedProfile: View {
    var body: some View {
        VStack(spacing: Spacing.s) {
            Image(systemName: "lock.circle")
                .font(.system(size: 44, weight: .light))
                .foregroundStyle(Color.ink)
                .accessibilityHidden(true)
            Text("profile.locked.title").font(.headline).foregroundStyle(Color.ink)
            Text("profile.locked.message")
                .font(.callout)
                .foregroundStyle(Color.subtle)
                .multilineTextAlignment(.center)
        }
        .padding(Spacing.xl)
        .frame(maxWidth: .infinity)
    }
}
