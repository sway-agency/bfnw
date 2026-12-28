import SwiftUI

struct HeartBurst: View {
    @State private var visible = false
    let trigger: Int

    var body: some View {
        Icon.heartFill.image(size: 110)
            .foregroundStyle(.white)
            .shadow(color: .black.opacity(0.3), radius: 10)
            .scaleEffect(visible ? 1 : 0.4)
            .opacity(visible ? 1 : 0)
            .allowsHitTesting(false)
            .accessibilityHidden(true)
            .onChange(of: trigger) {
                withAnimation(Motion.springSnap) { visible = true }
                Task {
                    try? await Task.sleep(for: .milliseconds(650))
                    withAnimation(.easeOut(duration: 0.25)) { visible = false }
                }
            }
    }
}
