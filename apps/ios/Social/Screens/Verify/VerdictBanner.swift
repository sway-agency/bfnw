import SwiftUI

struct VerdictBanner: View {
    enum Tone {
        case found, partial, unknown
    }

    let tone: Tone
    let title: LocalizedStringKey
    let message: LocalizedStringKey

    var body: some View {
        HStack(alignment: .top, spacing: Spacing.m) {
            Image(systemName: icon)
                .font(.system(size: 28, weight: .semibold))
                .foregroundStyle(color)
                .symbolEffect(.bounce, value: tone == .found)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: Spacing.xs) {
                Text(title).font(.heading).foregroundStyle(Color.ink)
                Text(message)
                    .font(.callout)
                    .foregroundStyle(Color.subtle)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 0)
        }
        .padding(Spacing.m + Spacing.xs)
        .background(color.opacity(0.1), in: RoundedRectangle(cornerRadius: Radius.card, style: .continuous))
        .overlay {
            RoundedRectangle(cornerRadius: Radius.card, style: .continuous).strokeBorder(color.opacity(0.3), lineWidth: 1)
        }
        .accessibilityElement(children: .combine)
    }

    private var icon: String {
        switch tone {
        case .found: "checkmark.seal.fill"
        case .partial: "exclamationmark.triangle.fill"
        case .unknown: "questionmark.circle.fill"
        }
    }

    private var color: Color {
        switch tone {
        case .found: .success
        case .partial: .orange
        case .unknown: .muted
        }
    }
}
