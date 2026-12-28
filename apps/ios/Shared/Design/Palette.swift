import SwiftUI

extension Color {
    static let ink = Color("ink")
    static let onInk = Color("onInk")
    static let accent = Color("accent")
    static let accentSoft = Color("accentSoft")
    static let success = Color("success")
    static let subtle = Color("subtle")
    static let muted = Color("muted")
    static let hairline = Color("hairline")
    static let canvas = Color("canvas")
    static let surface = Color("surface")
}

enum Radius {
    static let field: CGFloat = 12
    static let sheet: CGFloat = 20
    static let card: CGFloat = 22
}

enum Spacing {
    static let xs: CGFloat = 4
    static let s: CGFloat = 8
    static let m: CGFloat = 16
    static let l: CGFloat = 24
    static let xl: CGFloat = 40
}
