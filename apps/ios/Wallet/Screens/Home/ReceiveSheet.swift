import SwiftUI

struct ReceiveSheet: View {
    @Environment(NodeModel.self) private var model
    @Environment(\.dismiss) private var dismiss

    private var recipient: Recipient? {
        model.engine.map { Recipient(account: $0.identity.account) }
    }

    var body: some View {
        NavigationStack {
            VStack(spacing: Spacing.l) {
                Text("receive.message")
                    .font(.bodyText)
                    .foregroundStyle(Color.subtle)
                    .multilineTextAlignment(.center)
                if let recipient {
                    QRCodeView(text: recipient.shareText)
                        .padding(Spacing.m)
                        .background(Color.white, in: RoundedRectangle(cornerRadius: Radius.card, style: .continuous))
                        .frame(maxWidth: 260)
                    AddressText(address: recipient.hex)
                    Spacer()
                    ShareLink(item: recipient.shareText) {
                        Text("receive.share")
                            .font(.headline)
                            .frame(maxWidth: .infinity, minHeight: 48)
                            .foregroundStyle(Color.onInk)
                            .background(Color.ink, in: Capsule())
                    }
                }
            }
            .padding(Spacing.l)
            .background(Color.canvas.ignoresSafeArea())
            .navigationTitle("receive.title")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("common.close") { dismiss() }
                }
            }
        }
    }
}
