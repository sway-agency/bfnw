import SwiftUI

struct ParticipationView: View {
    @Environment(NodeModel.self) private var model
    let name: String

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.l) {
            Spacer()
            Image(systemName: "checkmark.shield")
                .font(.system(size: 44, weight: .light))
                .foregroundStyle(Color.accent)
                .accessibilityHidden(true)
            Text("participation.title")
                .font(.display)
                .foregroundStyle(Color.ink)
            Text("participation.message")
                .font(.bodyText)
                .foregroundStyle(Color.subtle)
            Spacer()
            ActionButton(title: "participation.yes") { model.join(name: name, participates: true) }
            ActionButton(title: "participation.later", style: .ghost) { model.join(name: name, participates: false) }
        }
        .padding(Spacing.l)
        .background(Color.canvas.ignoresSafeArea())
    }
}
