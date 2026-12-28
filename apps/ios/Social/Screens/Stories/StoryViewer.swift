import SwiftUI

struct StoryViewer: View {
    private static let photoSeconds = 5.0
    private static let videoSeconds = 6.0

    @Environment(SocialService.self) private var social
    @Environment(\.dismiss) private var dismiss
    @State private var group: Int
    @State private var index = 0
    @State private var progress: CGFloat = 0
    @State private var dragOffset: CGFloat = 0
    @State private var width: CGFloat = 1
    let groups: [[FeedPost]]

    init(groups: [[FeedPost]], group: Int) {
        self.groups = groups
        _group = State(initialValue: group)
    }

    var body: some View {
        ZStack(alignment: .top) {
            Color.black.ignoresSafeArea()
            if let story {
                StoryMedia(story: story)
                    .id(story.id)
                    .ignoresSafeArea()
                StoryOverlay(story: story, count: stories.count, index: index, progress: progress) { dismiss() }
            }
        }
        .contentShape(Rectangle())
        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width = $0 }
        .gesture(tapGesture)
        .simultaneousGesture(closeGesture)
        .offset(y: dragOffset)
        .statusBarHidden()
        .task(id: "\(group)-\(index)") { await play() }
    }

    private var stories: [FeedPost] {
        groups.indices.contains(group) ? groups[group] : []
    }

    private var story: FeedPost? {
        stories.indices.contains(index) ? stories[index] : nil
    }

    private var tapGesture: some Gesture {
        SpatialTapGesture().onEnded { tap in
            tap.location.x < width / 3 ? back() : next()
        }
    }

    private var closeGesture: some Gesture {
        DragGesture()
            .onChanged { dragOffset = max(0, $0.translation.height) }
            .onEnded { value in
                if value.translation.height > 120 { dismiss() } else { withAnimation { dragOffset = 0 } }
            }
    }

    private func play() async {
        guard let story else { return }
        social.seenStories.insert(story.id)
        progress = 0
        let seconds = story.isVideo ? Self.videoSeconds : Self.photoSeconds
        withAnimation(.linear(duration: seconds)) { progress = 1 }
        try? await Task.sleep(for: .seconds(seconds))
        guard !Task.isCancelled else { return }
        next()
    }

    private func next() {
        if index + 1 < stories.count {
            index += 1
        } else if group + 1 < groups.count {
            group += 1
            index = 0
        } else {
            dismiss()
        }
    }

    private func back() {
        if index > 0 {
            index -= 1
        } else if group > 0 {
            group -= 1
            index = 0
        }
    }
}
