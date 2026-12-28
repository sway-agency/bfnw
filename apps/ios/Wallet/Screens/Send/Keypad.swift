import SwiftUI

struct Keypad: View {
    private static let maxDigits = 9
    private static let keys = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "", "0", "delete"]

    @Binding var digits: String

    var body: some View {
        LazyVGrid(columns: Array(repeating: GridItem(.flexible()), count: 3), spacing: Spacing.s) {
            ForEach(Self.keys, id: \.self) { key in
                if key.isEmpty {
                    Color.clear.frame(height: 56)
                } else {
                    Button { press(key) } label: { label(for: key) }
                        .buttonStyle(PressStyle())
                }
            }
        }
        .sensoryFeedback(.selection, trigger: digits)
    }

    @ViewBuilder
    private func label(for key: String) -> some View {
        Group {
            if key == "delete" {
                Image(systemName: "delete.left").accessibilityLabel(Text("keypad.delete"))
            } else {
                Text(key)
            }
        }
        .font(.satoshi(28, .bold))
        .foregroundStyle(Color.ink)
        .frame(maxWidth: .infinity, minHeight: 56)
        .contentShape(Rectangle())
    }

    private func press(_ key: String) {
        if key == "delete" {
            digits = String(digits.dropLast())
        } else if digits.count < Self.maxDigits, !(digits.isEmpty && key == "0") {
            digits.append(key)
        }
    }
}
