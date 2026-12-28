import SwiftUI

struct SaveContactField: View {
    @State private var name = ""
    @State private var saved = false
    let account: Data

    var body: some View {
        if saved {
            Label("contact.saved", systemImage: "checkmark").font(.caption).foregroundStyle(Color.success)
        } else {
            HStack(spacing: Spacing.s) {
                TextField("contact.name", text: $name)
                    .font(.bodyText)
                    .textContentType(.givenName)
                    .padding(.horizontal, Spacing.m)
                    .padding(.vertical, Spacing.s + Spacing.xs)
                    .background(Color.surface, in: RoundedRectangle(cornerRadius: Radius.field, style: .continuous))
                Button("contact.save") {
                    ContactStore.shared.save(name, for: account)
                    saved = true
                }
                .font(.callout.weight(.bold))
                .disabled(name.trimmingCharacters(in: .whitespaces).isEmpty)
            }
        }
    }
}
