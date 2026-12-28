import SwiftUI

struct ProvenanceSummary: View {
    @Environment(SocialService.self) private var social
    let post: FeedPost

    var body: some View {
        Card {
            HStack(spacing: Spacing.s) {
                Image(systemName: post.isInscribed ? "checkmark.seal.fill" : "clock")
                    .foregroundStyle(post.isInscribed ? Color.success : Color.accent)
                    .accessibilityHidden(true)
                Text(post.isInscribed ? "provenance.inscribed" : "provenance.pending")
                    .font(.headline)
            }
            Text(origin)
                .font(.bodyText)
                .foregroundStyle(Color.subtle)
            LabeledContent("provenance.author", value: post.handle)
            if let media = post.media {
                LabeledContent("provenance.fingerprint") { AddressText(address: media) }
            }
            if let height = post.blockHeight {
                LabeledContent("provenance.block", value: height.formatted())
            }
            if let link = social.publicLink(for: post) {
                ShareLink(item: link) { Label("provenance.share", systemImage: "link") }
                    .font(.headline)
            }
            Text("provenance.disclaimer")
                .font(.caption)
                .foregroundStyle(Color.muted)
        }
        .font(.bodyText)
    }

    private var origin: LocalizedStringKey {
        switch PostOrigin(rawValue: post.origin) {
        case .captured: "provenance.origin.captured"
        case .imported: "provenance.origin.imported"
        default: "provenance.origin.text"
        }
    }
}
