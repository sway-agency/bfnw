import SwiftUI

enum ProfileTab: CaseIterable, Hashable {
    case grid, videos, sweets

    var kinds: String {
        switch self {
        case .grid: SocialService.gridKinds
        case .videos: "1"
        case .sweets: "2"
        }
    }

    var symbol: String {
        switch self {
        case .grid: "square.grid.3x3"
        case .videos: "play.rectangle"
        case .sweets: "text.bubble"
        }
    }

    var label: LocalizedStringKey {
        switch self {
        case .grid: "profile.tab.grid"
        case .videos: "profile.tab.videos"
        case .sweets: "profile.tab.sweets"
        }
    }
}
