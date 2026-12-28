import SwiftUI

struct StatusPill: View {
    enum Tone {
        case pending, done, failed
    }

    let title: LocalizedStringKey
    let tone: Tone

    var body: some View {
        Text(title)
            .font(.caption)
            .padding(.horizontal, 10)
            .padding(.vertical, 4)
            .foregroundStyle(foreground)
            .background(background, in: Capsule())
    }

    private var foreground: Color {
        switch tone {
        case .pending: .subtle
        case .done: .success
        case .failed: .accent
        }
    }

    private var background: Color {
        switch tone {
        case .pending: .hairline
        case .done: .success.opacity(0.12)
        case .failed: .accentSoft
        }
    }
}
