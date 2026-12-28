import SwiftUI

struct ProofCard: View {
    let entry: ActivityEntry

    var body: some View {
        Card {
            Label("proof.title", systemImage: "checkmark.seal")
                .font(.headline)
                .foregroundStyle(Color.ink)
            Text(message)
                .font(.caption)
                .foregroundStyle(Color.subtle)
            if entry.kind == .sent || entry.kind == .received {
                ReviewRow(label: "proof.id") { AddressText(address: entry.id) }
            }
            if let height = entry.height {
                ReviewRow(label: "proof.block") {
                    Text(height.formatted()).font(.headline).monospacedDigit()
                }
            }
        }
    }

    private var message: LocalizedStringKey {
        switch entry.kind {
        case .welcome: "proof.welcome"
        case .reward: "proof.reward"
        case .sent, .received: "proof.message"
        }
    }
}
