import SwiftUI

extension Font {
    private static let family = "Satoshi Variable"

    static func satoshi(_ size: CGFloat, _ weight: Font.Weight = .regular, relativeTo style: Font.TextStyle = .body) -> Font {
        .custom(family, size: size, relativeTo: style).weight(weight)
    }

    static let display = satoshi(30, .black, relativeTo: .largeTitle)
    static let heading = satoshi(20, .bold, relativeTo: .title2)
    static let headline = satoshi(16, .bold, relativeTo: .headline)
    static let bodyText = satoshi(16, .regular, relativeTo: .body)
    static let callout = satoshi(15, .medium, relativeTo: .callout)
    static let caption = satoshi(13, .medium, relativeTo: .caption)
    static let micro = satoshi(12, .medium, relativeTo: .caption2)
    static let amountLarge = satoshi(48, .black, relativeTo: .largeTitle)
}
