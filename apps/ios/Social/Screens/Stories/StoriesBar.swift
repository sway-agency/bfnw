import SwiftUI

struct StoriesBar: View {
    @Environment(SocialService.self) private var social
    @State private var opened: StoryStart?
    let onAddStory: () -> Void

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(alignment: .top, spacing: Spacing.m) {
                if !hasOwnStory {
                    StoryBubble(name: social.node.settings.deviceName, preview: nil, label: "stories.yours", state: .add)
                        .onTapGesture(perform: onAddStory)
                }
                ForEach(Array(groups.enumerated()), id: \.offset) { index, group in
                    if let first = group.first {
                        StoryBubble(
                            name: first.handle, preview: first.preview,
                            label: first.author == social.myAccount ? "stories.yours" : nil,
                            state: group.allSatisfy { social.seenStories.contains($0.id) } ? .seen : .unseen
                        )
                        .onTapGesture { opened = StoryStart(group: index) }
                    }
                }
            }
            .padding(.horizontal, Spacing.m)
            .padding(.vertical, Spacing.s)
        }
        .fullScreenCover(item: $opened) { start in
            StoryViewer(groups: groups, group: start.group)
        }
    }

    private var groups: [[FeedPost]] {
        social.storyAuthors
    }

    private var hasOwnStory: Bool {
        groups.first?.first?.author == social.myAccount
    }
}

struct StoryStart: Identifiable {
    let group: Int
    var id: Int { group }
}
