import SwiftUI

struct AmountText: View {
    enum Sign {
        case none, credit, debit
    }

    let units: UInt64
    var sign: Sign = .none
    var font: Font = .headline

    var body: some View {
        Text(label)
            .font(font)
            .monospacedDigit()
            .lineLimit(1)
            .minimumScaleFactor(0.4)
            .foregroundStyle(sign == .credit ? Color.success : Color.ink)
            .contentTransition(.numericText(value: Double(units)))
    }

    private var label: String {
        let number = units.formatted(.number.grouping(.automatic))
        let prefix = switch sign {
        case .none: ""
        case .credit: "+"
        case .debit: "\u{2212}"
        }
        return String(localized: "amount \(prefix)\(number)")
    }
}
