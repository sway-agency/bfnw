import SwiftUI

struct AccountCard: View {
    let balance: UInt64
    let isReady: Bool
    let onSend: () -> Void
    let onReceive: () -> Void

    var body: some View {
        Card {
            Text("account.title")
                .font(.caption)
                .foregroundStyle(Color.subtle)
            if isReady {
                AmountText(units: balance, font: .amountLarge)
            } else {
                Capsule().fill(Color.hairline).frame(width: 180, height: 44)
            }
            HStack(spacing: Spacing.s) {
                ActionButton(title: "account.send", action: onSend)
                ActionButton(title: "account.receive", style: .ghost, action: onReceive)
            }
            .padding(.top, Spacing.s)
        }
    }
}
