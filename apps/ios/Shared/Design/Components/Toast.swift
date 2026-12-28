import SwiftUI

struct Toast: View {
    let message: LocalizedStringResource

    var body: some View {
        Text(message)
            .font(.bodyText)
            .foregroundStyle(Color.onInk)
            .padding(.horizontal, Spacing.l)
            .padding(.vertical, Spacing.m)
            .background(Color.ink, in: RoundedRectangle(cornerRadius: Radius.sheet, style: .continuous))
            .padding(.horizontal, Spacing.m)
            .transition(.move(edge: .bottom).combined(with: .opacity))
    }
}

extension View {
    func toast(_ message: Binding<LocalizedStringResource?>) -> some View {
        overlay(alignment: .bottom) {
            if let value = message.wrappedValue {
                Toast(message: value)
                    .padding(.bottom, Spacing.l)
                    .task(id: value.key) {
                        try? await Task.sleep(for: .seconds(3))
                        withAnimation(Motion.exit) { message.wrappedValue = nil }
                    }
            }
        }
        .animation(Motion.enter, value: message.wrappedValue?.key)
    }
}
