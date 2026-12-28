import SwiftUI

struct Avatar: View {
    let name: String
    var size: CGFloat = 40

    var body: some View {
        Text(initial)
            .font(.satoshi(size * 0.42, .bold))
            .foregroundStyle(Color.accent)
            .frame(width: size, height: size)
            .background(Color.accentSoft, in: Circle())
            .accessibilityHidden(true)
    }

    private var initial: String {
        name.trimmingCharacters(in: .whitespaces).first.map { String($0).uppercased() } ?? "?"
    }
}
