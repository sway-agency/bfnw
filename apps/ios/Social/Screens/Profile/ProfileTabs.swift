import SwiftUI

struct ProfileTabs: View {
    @Binding var selection: ProfileTab
    @Namespace private var underline

    var body: some View {
        HStack(spacing: 0) {
            ForEach(ProfileTab.allCases, id: \.self) { tab in
                Button {
                    withAnimation(Motion.springSnap) { selection = tab }
                } label: {
                    VStack(spacing: Spacing.s) {
                        Image(systemName: tab.symbol)
                            .font(.title3)
                            .foregroundStyle(selection == tab ? Color.ink : Color.muted)
                        ZStack {
                            Rectangle().fill(.clear).frame(height: 1.5)
                            if selection == tab {
                                Rectangle().fill(Color.ink).frame(height: 1.5)
                                    .matchedGeometryEffect(id: "underline", in: underline)
                            }
                        }
                    }
                    .frame(maxWidth: .infinity)
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text(tab.label))
                .accessibilityAddTraits(selection == tab ? .isSelected : [])
            }
        }
        .overlay(alignment: .bottom) { Rectangle().fill(Color.hairline).frame(height: 0.5) }
        .sensoryFeedback(.selection, trigger: selection)
    }
}
