import SwiftUI

struct VerifyExplainer: View {
    var body: some View {
        Card {
            Text("verify.how.title").font(.headline)
            step(icon: "number", text: "verify.how.fingerprint")
            step(icon: "cube.transparent", text: "verify.how.chain")
            step(icon: "eye.slash", text: "verify.how.private")
        }
    }

    private func step(icon: String, text: LocalizedStringKey) -> some View {
        HStack(alignment: .top, spacing: Spacing.m) {
            Image(systemName: icon)
                .font(.callout.weight(.semibold))
                .foregroundStyle(Color.accent)
                .frame(width: 22)
                .accessibilityHidden(true)
            Text(text)
                .font(.callout)
                .foregroundStyle(Color.subtle)
                .fixedSize(horizontal: false, vertical: true)
        }
    }
}
