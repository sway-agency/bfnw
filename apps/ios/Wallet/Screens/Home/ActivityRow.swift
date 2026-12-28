import SwiftUI

struct ActivityRow: View {
    @Environment(NodeModel.self) private var model
    let entry: ActivityEntry

    var body: some View {
        HStack(spacing: Spacing.m) {
            ActivityIcon(kind: entry.kind, name: title)
            VStack(alignment: .leading, spacing: 2) {
                Text(title)
                    .font(.callout.weight(.bold))
                    .foregroundStyle(Color.ink)
                    .lineLimit(1)
                HStack(spacing: Spacing.s) {
                    Text(entry.date, format: .relative(presentation: .named))
                        .font(.caption)
                        .foregroundStyle(Color.muted)
                    if entry.status == .pending {
                        StatusPill(title: "status.pending", tone: .pending)
                    }
                }
            }
            .layoutPriority(1)
            Spacer(minLength: Spacing.s)
            AmountText(units: entry.units, sign: entry.sign, font: .callout.weight(.bold))
                .fixedSize()
        }
        .padding(.horizontal, Spacing.m)
        .padding(.vertical, Spacing.s + Spacing.xs)
        .contentShape(Rectangle())
    }

    private var title: String {
        switch entry.kind {
        case .welcome: String(localized: "activity.welcome")
        case .reward: String(localized: "activity.reward")
        case .received, .sent: model.name(of: entry.counterpart) ?? String(localized: "activity.unknown")
        }
    }
}
