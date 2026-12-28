import SwiftUI

struct VerifyHero: View {
    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.s) {
            Image(systemName: "checkmark.seal.fill")
                .font(.system(size: 34, weight: .semibold))
                .foregroundStyle(Color.accent)
                .symbolRenderingMode(.hierarchical)
                .accessibilityHidden(true)
            Text("verify.hero.title")
                .font(.display)
                .foregroundStyle(Color.ink)
                .fixedSize(horizontal: false, vertical: true)
            Text("verify.intro")
                .font(.bodyText)
                .foregroundStyle(Color.subtle)
                .fixedSize(horizontal: false, vertical: true)
        }
    }
}
