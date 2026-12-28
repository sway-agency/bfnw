import SwiftUI

struct VerifyTextField: View {
    @Binding var text: String
    let onCheck: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.s) {
            TextField("verify.text.placeholder", text: $text, axis: .vertical)
                .font(.bodyText)
                .lineLimit(3...8)
                .padding(Spacing.m)
                .background(Color.surface, in: RoundedRectangle(cornerRadius: Radius.field, style: .continuous))
            ActionButton(title: "verify.text.check", style: .soft, action: onCheck)
                .disabled(text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
        }
    }
}
