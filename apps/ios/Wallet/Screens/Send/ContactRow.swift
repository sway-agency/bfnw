import SwiftUI

struct ContactRow: View {
    let recipient: Recipient

    var body: some View {
        HStack(spacing: Spacing.m) {
            Avatar(name: recipient.displayName, size: 36)
            VStack(alignment: .leading, spacing: 1) {
                Text(recipient.displayName).font(.callout.weight(.bold)).foregroundStyle(Color.ink)
                Text(verbatim: recipient.hex.prefix(6) + "\u{2026}" + recipient.hex.suffix(6))
                    .font(.micro.monospaced())
                    .foregroundStyle(Color.muted)
            }
        }
    }
}
