import SwiftUI

struct ReactionLabel: View {
    static let inlineSize: CGFloat = 24
    static let reelSize: CGFloat = 30

    let icon: Icon
    let count: UInt64
    var vertical = false

    var body: some View {
        if vertical {
            VStack(spacing: 5) {
                icon.image(size: Self.reelSize)
                Text(count, format: .number.notation(.compactName))
                    .font(.system(size: 13, weight: .semibold))
                    .foregroundStyle(.white)
                    .monospacedDigit()
                    .contentTransition(.numericText())
            }
            .frame(width: 48)
            .shadow(color: .black.opacity(0.35), radius: 3, y: 1)
        } else {
            HStack(spacing: 6) {
                icon.image(size: Self.inlineSize)
                if count > 0 {
                    Text(count, format: .number.notation(.compactName))
                        .font(.system(size: 15, weight: .medium))
                        .monospacedDigit()
                        .contentTransition(.numericText())
                }
            }
        }
    }
}
