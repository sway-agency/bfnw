import SwiftUI

struct ReviewStep: View {
    @Environment(NodeModel.self) private var model
    @State private var isSending = false
    @State private var failure: LocalizedStringKey?
    let peer: Recipient
    let units: UInt64
    let onSent: (String) -> Void

    private var isFirstTransfer: Bool {
        !(model.activity?.entries.contains { $0.counterpart == peer.account } ?? false)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.l) {
            Text("review.title")
                .font(.display)
                .foregroundStyle(Color.ink)
            Card {
                ReviewRow(label: "review.amount") { AmountText(units: units) }
                ReviewRow(label: "review.recipient") {
                    VStack(alignment: .trailing, spacing: Spacing.xs) {
                        Text(peer.displayName).font(.headline).foregroundStyle(Color.ink)
                        AddressText(address: peer.hex)
                    }
                }
                ReviewRow(label: "review.fees") { Text("review.fees.none").font(.headline).foregroundStyle(Color.ink) }
                Divider().overlay(Color.hairline)
                ReviewRow(label: "review.total") { AmountText(units: units) }
            }
            if isFirstTransfer {
                StatusPill(title: "review.first \(peer.displayName)", tone: .pending)
            }
            Spacer()
            if let failure {
                Text(failure).font(.caption).foregroundStyle(Color.accent)
            }
            Text("review.irreversible")
                .font(.caption)
                .foregroundStyle(Color.muted)
            ActionButton(title: "review.send \(units.formatted())", isLoading: isSending) {
                Task { await send() }
            }
        }
        .padding(Spacing.l)
        .background(Color.canvas.ignoresSafeArea())
        .navigationBarTitleDisplayMode(.inline)
    }

    private func send() async {
        isSending = true
        failure = nil
        defer { isSending = false }
        do {
            let response = try await model.send(units, to: peer)
            if response.status == "pending" {
                onSent(response.hash)
            } else {
                failure = "review.rejected"
            }
        } catch NetworkError.status, NetworkError.invalidURL {
            failure = "review.offline"
        } catch is URLError {
            failure = "review.offline"
        } catch {
            failure = "review.cancelled"
        }
    }
}

struct ReviewRow<Value: View>: View {
    let label: LocalizedStringKey
    @ViewBuilder let value: Value

    var body: some View {
        HStack(alignment: .firstTextBaseline) {
            Text(label).font(.bodyText).foregroundStyle(Color.subtle)
            Spacer()
            value
        }
    }
}
