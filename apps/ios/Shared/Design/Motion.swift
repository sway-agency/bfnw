import SwiftUI

enum Motion {
    static let enter = Animation.timingCurve(0.16, 1, 0.3, 1, duration: 0.55)
    static let exit = Animation.easeIn(duration: 0.2)
    static let springSnap = Animation.interpolatingSpring(stiffness: 380, damping: 32)
    static let springOrganic = Animation.interpolatingSpring(stiffness: 180, damping: 15)
}
