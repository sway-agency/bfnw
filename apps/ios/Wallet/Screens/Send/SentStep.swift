import SwiftUI

struct SentStep: View {
    @Environment(NodeModel.self) private var model
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var appeared = false
    let hash: String
    let peer: Recipient
    let units: UInt64
    let onDone: () -> Void

    private var settled: Bool { model.activity?.entry(id: hash)?.status == .settled }

    var body: some View {
        VStack(spacing: Spacing.l) {
            Spacer()
            Image(systemName: settled ? "checkmark.circle.fill" : "paperplane.circle.fill")
                .font(.system(size: 72))
                .foregroundStyle(settled ? Color.success : Color.ink)
                .scaleEffect(appeared || reduceMotion ? 1 : 0.6)
                .contentTransition(.symbolEffect(.replace))
                .accessibilityHidden(true)
            Text(settled ? "sent.settled" : "sent.pending")
                .font(.display)
                .foregroundStyle(Color.ink)
                .multilineTextAlignment(.center)
            HStack(spacing: Spacing.s) {
                AmountText(units: units)
                Text("sent.to \(peer.displayName)").font(.bodyText).foregroundStyle(Color.subtle)
            }
            StatusPill(title: settled ? "status.settled" : "status.pending", tone: settled ? .done : .pending)
            Spacer()
            if peer.name == nil {
                SaveContactField(account: peer.account)
            }
            ActionButton(title: "sent.done", action: onDone)
        }
        .padding(Spacing.l)
        .background(Color.canvas.ignoresSafeArea())
        .navigationBarBackButtonHidden()
        .sensoryFeedback(.success, trigger: settled)
        .onAppear { withAnimation(Motion.springOrganic) { appeared = true } }
        .animation(Motion.enter, value: settled)
    }
}
