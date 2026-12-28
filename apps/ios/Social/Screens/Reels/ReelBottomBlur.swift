import SwiftUI

struct ReelBottomBlur: View {
    private static let fadeStart = UnitPoint(x: 0.5, y: 0.6)

    var body: some View {
        ZStack {
            Rectangle()
                .fill(.ultraThinMaterial)
                .environment(\.colorScheme, .dark)
                .mask(LinearGradient(colors: [.clear, .black], startPoint: Self.fadeStart, endPoint: .bottom))
            LinearGradient(
                colors: [.clear, .black.opacity(0.4), .black.opacity(0.75)],
                startPoint: Self.fadeStart,
                endPoint: .bottom
            )
        }
        .ignoresSafeArea()
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}
