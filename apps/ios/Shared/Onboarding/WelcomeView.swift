import SwiftUI

struct WelcomeView: View {
    let title: LocalizedStringKey
    let message: LocalizedStringKey
    private let markHeight: CGFloat = 72
    @State private var name = ""
    @State private var showsParticipation = false
    @FocusState private var nameFocused: Bool

    private var trimmedName: String { name.trimmingCharacters(in: .whitespacesAndNewlines) }

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: Spacing.l) {
                Spacer()
                Image("brand.logo.mark")
                    .renderingMode(.template)
                    .resizable()
                    .scaledToFit()
                    .frame(height: markHeight)
                    .foregroundStyle(Color.ink)
                    .accessibilityHidden(true)
                Text(title)
                    .font(.display)
                    .foregroundStyle(Color.ink)
                Text(message)
                    .font(.bodyText)
                    .foregroundStyle(Color.subtle)
                TextField("welcome.name", text: $name)
                    .font(.bodyText)
                    .textContentType(.givenName)
                    .submitLabel(.continue)
                    .focused($nameFocused)
                    .padding(Spacing.m)
                    .background(Color.surface, in: RoundedRectangle(cornerRadius: Radius.field, style: .continuous))
                    .onSubmit { if !trimmedName.isEmpty { showsParticipation = true } }
                Spacer()
                if trimmedName.isEmpty {
                    Text("welcome.name.hint")
                        .font(.caption)
                        .foregroundStyle(Color.muted)
                }
                ActionButton(title: "welcome.continue") { showsParticipation = true }
                    .disabled(trimmedName.isEmpty)
                    .opacity(trimmedName.isEmpty ? 0.4 : 1)
            }
            .padding(Spacing.l)
            .background(Color.canvas.ignoresSafeArea())
            .navigationDestination(isPresented: $showsParticipation) {
                ParticipationView(name: trimmedName)
            }
            .onAppear { nameFocused = true }
        }
    }
}
