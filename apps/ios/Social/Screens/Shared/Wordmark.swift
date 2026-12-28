import SwiftUI

struct Wordmark: View {
    static let fullHeight: CGFloat = 29
    static let compactHeight: CGFloat = 18

    var height: CGFloat = fullHeight

    var body: some View {
        Image("brand.logo")
            .renderingMode(.template)
            .resizable()
            .scaledToFit()
            .frame(height: height)
            .foregroundStyle(Color.ink)
            .accessibilityLabel(Text(verbatim: "Sway"))
    }
}
