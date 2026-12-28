import SwiftUI

struct ActivityIcon: View {
    let kind: ActivityEntry.Kind
    let name: String

    var body: some View {
        switch kind {
        case .reward: symbol("shield.lefthalf.filled", tint: .success)
        case .welcome: symbol("gift.fill", tint: .accent)
        case .sent, .received: Avatar(name: name)
        }
    }

    private func symbol(_ systemName: String, tint: Color) -> some View {
        Image(systemName: systemName)
            .font(.callout)
            .foregroundStyle(tint)
            .frame(width: 40, height: 40)
            .background(tint.opacity(0.12), in: Circle())
            .accessibilityHidden(true)
    }
}
