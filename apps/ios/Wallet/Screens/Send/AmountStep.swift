import SwiftUI

struct AmountStep: View {
    @Environment(NodeModel.self) private var model
    @State private var digits = ""
    let peer: Recipient
    let onContinue: (UInt64) -> Void

    private var units: UInt64 { UInt64(digits) ?? 0 }
    private var balance: UInt64 { model.status.balance }
    private var problem: LocalizedStringKey? {
        if units == 0 { return "amount.hint" }
        if units > balance { return "amount.insufficient \(balance.formatted())" }
        return nil
    }

    var body: some View {
        VStack(spacing: Spacing.l) {
            VStack(spacing: Spacing.s) {
                Avatar(name: peer.displayName, size: 56)
                Text("amount.to \(peer.displayName)")
                    .font(.bodyText)
                    .foregroundStyle(Color.subtle)
            }
            Spacer()
            AmountText(units: units, font: .amountLarge)
                .animation(Motion.springSnap, value: units)
            Text("amount.available \(balance.formatted())")
                .font(.caption)
                .foregroundStyle(Color.muted)
            Spacer()
            Keypad(digits: $digits)
            if let problem {
                Text(problem)
                    .font(.caption)
                    .foregroundStyle(units > balance ? Color.accent : Color.muted)
            }
            ActionButton(title: "amount.continue") { onContinue(units) }
                .disabled(problem != nil)
                .opacity(problem == nil ? 1 : 0.4)
        }
        .padding(Spacing.l)
        .background(Color.canvas.ignoresSafeArea())
        .navigationTitle("amount.title")
        .navigationBarTitleDisplayMode(.inline)
    }
}
