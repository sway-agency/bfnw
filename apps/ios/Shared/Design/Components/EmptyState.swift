import SwiftUI

struct EmptyState: View {
    let title: LocalizedStringKey
    let message: LocalizedStringKey
    var actionTitle: LocalizedStringKey?
    var action: (() -> Void)?

    var body: some View {
        VStack(spacing: Spacing.s) {
            Text(title).font(.headline).foregroundStyle(Color.ink)
            Text(message)
                .font(.bodyText)
                .foregroundStyle(Color.subtle)
                .multilineTextAlignment(.center)
            if let actionTitle, let action {
                ActionButton(title: actionTitle, style: .ghost, action: action)
                    .padding(.top, Spacing.s)
            }
        }
        .padding(.vertical, Spacing.xl)
        .frame(maxWidth: .infinity)
    }
}
