import SwiftUI

struct RecipientStep: View {
    @State private var contacts = ContactStore.shared
    @State private var pasted = ""
    @State private var scanning = false
    let onPick: (Recipient) -> Void

    private var parsed: Recipient? { Recipient.parse(pasted) }

    var body: some View {
        List {
            Section {
                if QRScanner.isAvailable {
                    Button { scanning = true } label: {
                        Label("recipient.scan", systemImage: "qrcode.viewfinder").font(.callout.weight(.bold))
                    }
                }
                TextField("recipient.paste", text: $pasted, axis: .vertical)
                    .font(.caption.monospaced())
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                if let parsed {
                    Button { onPick(parsed) } label: {
                        Label("recipient.use \(parsed.displayName)", systemImage: "arrow.right.circle.fill")
                    }
                } else if !pasted.isEmpty {
                    Text("recipient.invalid").font(.caption).foregroundStyle(Color.accent)
                }
            } footer: {
                Text("recipient.privacy").font(.micro)
            }
            Section("recipient.contacts") {
                if contacts.contacts.isEmpty {
                    Text("recipient.empty.message").font(.caption).foregroundStyle(Color.muted)
                }
                ForEach(contacts.contacts, id: \.account) { contact in
                    Button { onPick(contact) } label: { ContactRow(recipient: contact) }
                }
            }
        }
        .navigationTitle("recipient.title")
        .navigationBarTitleDisplayMode(.inline)
        .fullScreenCover(isPresented: $scanning) {
            QRScanner { code in
                scanning = false
                if let found = Recipient.parse(code) { onPick(found) } else { pasted = code }
            }
            .ignoresSafeArea()
        }
    }
}
