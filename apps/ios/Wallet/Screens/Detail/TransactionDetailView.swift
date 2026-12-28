import SwiftUI

struct TransactionDetailView: View {
    @Environment(NodeModel.self) private var model
    let entryId: String

    var body: some View {
        ScrollView {
            if let entry = model.activity?.entry(id: entryId) {
                content(entry)
            }
        }
        .background(Color.canvas.ignoresSafeArea())
        .navigationBarTitleDisplayMode(.inline)
    }

    private func content(_ entry: ActivityEntry) -> some View {
        VStack(spacing: Spacing.l) {
            Avatar(name: counterpartName(entry), size: 64)
            Text(title(entry))
                .font(.bodyText)
                .foregroundStyle(Color.subtle)
            AmountText(units: entry.units, sign: entry.sign, font: .amountLarge)
            StatusPill(title: entry.status == .pending ? "status.pending" : "status.settled",
                       tone: entry.status == .pending ? .pending : .done)
            Card {
                ReviewRow(label: "detail.date") {
                    Text(entry.date.formatted(date: .abbreviated, time: .shortened)).font(.headline)
                }
                if let counterpart = entry.counterpart {
                    ReviewRow(label: "detail.account") { AddressText(address: counterpart.hex) }
                }
            }
            ProofCard(entry: entry)
        }
        .padding(Spacing.m)
    }

    private func counterpartName(_ entry: ActivityEntry) -> String {
        [.welcome, .reward].contains(entry.kind) ? "Sway" : model.name(of: entry.counterpart) ?? "?"
    }

    private func title(_ entry: ActivityEntry) -> String {
        let name = counterpartName(entry)
        return switch entry.kind {
        case .welcome: String(localized: "activity.welcome")
        case .reward: String(localized: "activity.reward")
        case .received: String(localized: "detail.from \(name)")
        case .sent: String(localized: "detail.to \(name)")
        }
    }
}
