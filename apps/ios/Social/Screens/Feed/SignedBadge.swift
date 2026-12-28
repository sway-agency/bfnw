import SwiftUI

struct SignedBadge: View {
    let isInscribed: Bool

    var body: some View {
        Image(systemName: isInscribed ? "checkmark.seal.fill" : "clock.badge.checkmark")
            .font(.caption)
            .foregroundStyle(isInscribed ? Color.success : Color.muted)
            .accessibilityLabel(Text(isInscribed ? "post.signed" : "post.pending"))
    }
}
