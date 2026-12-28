import PhotosUI
import SwiftUI

enum ComposeKind: CaseIterable, Hashable {
    case photo, video, sweet, story

    var label: LocalizedStringKey {
        switch self {
        case .photo: "compose.kind.photo"
        case .video: "compose.kind.video"
        case .sweet: "compose.kind.sweet"
        case .story: "compose.kind.story"
        }
    }

    var library: PHPickerFilter {
        switch self {
        case .photo, .sweet: .images
        case .video: .videos
        case .story: .any(of: [.images, .videos])
        }
    }

    var pickPrompt: LocalizedStringKey {
        switch self {
        case .video: "compose.pick.video"
        case .story: "compose.pick.story"
        case .photo, .sweet: "compose.pick.photo"
        }
    }

    var acceptsVideo: Bool { self == .video || self == .story }
    var acceptsPhoto: Bool { self != .video }
    var hasText: Bool { self != .story }
}
