import SwiftUI

struct SendFlow: View {
    enum Step: Hashable {
        case amount(Recipient)
        case review(Recipient, UInt64)
        case sent(String, Recipient, UInt64)
    }

    @Environment(\.dismiss) private var dismiss
    @State private var path: [Step] = []
    let onFinish: (LocalizedStringResource?) -> Void

    var body: some View {
        NavigationStack(path: $path) {
            RecipientStep { path.append(.amount($0)) }
                .navigationDestination(for: Step.self) { step in
                    switch step {
                    case .amount(let peer):
                        AmountStep(peer: peer) { path.append(.review(peer, $0)) }
                    case .review(let peer, let units):
                        ReviewStep(peer: peer, units: units) { path.append(.sent($0, peer, units)) }
                    case .sent(let hash, let peer, let units):
                        SentStep(hash: hash, peer: peer, units: units) {
                            dismiss()
                            onFinish(nil)
                        }
                    }
                }
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) {
                        Button("common.cancel") { dismiss() }
                    }
                }
        }
        .interactiveDismissDisabled(!path.isEmpty)
    }
}
