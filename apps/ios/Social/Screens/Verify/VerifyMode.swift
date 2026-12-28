import SwiftUI

enum VerifyMode: CaseIterable, Hashable {
    case media, text, link

    var label: LocalizedStringKey {
        switch self {
        case .media: "verify.mode.media"
        case .text: "verify.mode.text"
        case .link: "verify.mode.link"
        }
    }
}
