import SwiftUI

struct UsernameField: View {
    @Binding var username: String

    var body: some View {
        HStack(spacing: 2) {
            Text("@").foregroundStyle(Color.subtle)
            TextField("profile.edit.username", text: $username)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .keyboardType(.asciiCapable)
                .onChange(of: username) { _, value in
                    let lowered = value.lowercased()
                    if lowered != value { username = lowered }
                }
        }
    }
}
