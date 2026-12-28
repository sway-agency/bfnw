import SwiftUI
import UIKit

struct AddressText: View {
    let address: String
    @State private var copied = false

    var body: some View {
        Button {
            UIPasteboard.general.string = address
            copied = true
        } label: {
            HStack(spacing: Spacing.xs) {
                Text(address.prefix(6)).foregroundStyle(Color.ink)
                Text("\u{2026}").foregroundStyle(Color.muted)
                Text(address.suffix(6)).foregroundStyle(Color.ink)
                Image(systemName: copied ? "checkmark" : "doc.on.doc")
                    .foregroundStyle(Color.muted)
            }
            .font(.caption.monospaced())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text("address.copy"))
        .sensoryFeedback(.success, trigger: copied)
    }
}
