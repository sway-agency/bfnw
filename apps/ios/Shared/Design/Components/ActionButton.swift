import SwiftUI

struct ActionButton: View {
    enum Style {
        case solid, ghost, soft, danger
    }

    let title: LocalizedStringKey
    var style: Style = .solid
    var isLoading = false
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            ZStack {
                Text(title)
                    .lineLimit(1)
                    .opacity(isLoading ? 0 : 1)
                if isLoading {
                    ProgressView().tint(foreground)
                }
            }
            .font(.headline)
            .frame(maxWidth: .infinity, minHeight: 48)
            .foregroundStyle(foreground)
            .background(background, in: Capsule())
            .overlay {
                if style == .ghost { Capsule().strokeBorder(Color.hairline) }
            }
        }
        .buttonStyle(PressStyle())
        .disabled(isLoading)
    }

    private var foreground: Color {
        switch style {
        case .solid: .onInk
        case .ghost, .soft: .ink
        case .danger: .red
        }
    }

    private var background: Color {
        switch style {
        case .solid: .ink
        case .ghost: .clear
        case .soft: .hairline
        case .danger: .red.opacity(0.08)
        }
    }
}

struct PressStyle: ButtonStyle {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed && !reduceMotion ? 0.97 : 1)
            .opacity(configuration.isPressed ? 0.85 : 1)
            .animation(reduceMotion ? nil : Motion.springOrganic, value: configuration.isPressed)
    }
}
