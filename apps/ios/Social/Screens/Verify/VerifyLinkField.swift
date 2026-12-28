import SwiftUI

struct VerifyLinkField: View {
    @Binding var link: String
    let onCheck: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.s) {
            HStack(spacing: Spacing.s) {
                Image(systemName: "link").foregroundStyle(Color.muted).accessibilityHidden(true)
                TextField("verify.link.placeholder", text: $link)
                    .font(.bodyText)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .keyboardType(.URL)
                    .submitLabel(.go)
                    .onSubmit(onCheck)
                if link.isEmpty {
                    PasteButton(payloadType: String.self) { strings in
                        link = strings.first ?? ""
                    }
                    .labelStyle(.iconOnly)
                    .buttonBorderShape(.capsule)
                }
            }
            .padding(Spacing.m)
            .background(Color.surface, in: RoundedRectangle(cornerRadius: Radius.field, style: .continuous))
            Text("verify.link.hint").font(.caption).foregroundStyle(Color.muted)
            ActionButton(title: "verify.text.check", style: .solid, action: onCheck)
                .disabled(SwayLink.postId(in: link) == nil)
        }
    }
}
