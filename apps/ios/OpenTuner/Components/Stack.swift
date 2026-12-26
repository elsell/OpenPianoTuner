import SwiftUI

/// Lays views out in a line and shares the spare room by their `grow`, as docs/architecture.md describes.
///
/// Views that don't grow get the size they want. When there isn't enough room for that, every view gives way towards the
/// smallest size it can take, and only then does the stack ask for more than it was offered, so nothing is ever cut off.
struct Stack: Layout {
    let axis: Axis
    var gap: CGFloat = 0
    var across: Across = .fill
    enum Across { case fill, start, center, baseline }

    /// What the views said they need, kept until one of them changes: this is asked for many times a second.
    struct Sizes {
        fileprivate var known: [(offer: ProposedViewSize, sizes: [CGSize])] = []
    }
    func makeCache(subviews: Subviews) -> Sizes { Sizes() }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout Sizes) -> CGSize {
        if axis == .vertical {
            let width = proposal.width ?? subviews.map { $0.sizeThatFits(.unspecified).width }.max() ?? 0
            if proposal.height == .infinity, subviews.contains(where: { $0[Grow.self] > 0 }) { return CGSize(width: width, height: .infinity) }
            let heights = self.heights(subviews, width: width, offered: proposal.height, &cache)
            return CGSize(width: width, height: heights.reduce(0, +) + gaps(subviews))
        }
        let widths = self.widths(subviews, offered: proposal.width, &cache)
        let boxes = zip(subviews, widths).map { $0.sizeThatFits(.init(width: $1, height: nil)) }
        var height = boxes.map(\.height).max() ?? 0
        if let offered = proposal.height {
            let least = zip(subviews, widths).map { $0.sizeThatFits(.init(width: $1, height: 0)).height }.max() ?? 0
            let most = zip(subviews, widths).map { $0.sizeThatFits(.init(width: $1, height: .infinity)).height }.max() ?? 0
            height = max(least, min(offered, most))
        } else if across == .baseline {
            height = baselineBox(subviews, widths).height
        }
        return CGSize(width: widths.reduce(0, +) + gaps(subviews), height: height)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout Sizes) {
        if axis == .vertical {
            var y = bounds.minY
            for (view, height) in zip(subviews, heights(subviews, width: bounds.width, offered: bounds.height, &cache)) {
                view.place(at: CGPoint(x: bounds.minX, y: y), proposal: .init(width: bounds.width, height: height))
                y += height + gap
            }
            return
        }
        let widths = self.widths(subviews, offered: bounds.width, &cache)
        let ascent = across == .baseline ? baselineBox(subviews, widths).ascent : 0
        var x = bounds.minX
        for (view, width) in zip(subviews, widths) {
            let offer = ProposedViewSize(width: width, height: bounds.height)
            let y = switch across {
            case .fill, .start: bounds.minY
            case .center: bounds.midY - min(view.sizeThatFits(offer).height, bounds.height) / 2
            case .baseline: bounds.minY + ascent - view.dimensions(in: offer)[.firstTextBaseline]
            }
            view.place(at: CGPoint(x: x, y: y), proposal: offer)
            x += width + gap
        }
    }

    private func gaps(_ subviews: Subviews) -> CGFloat { gap * CGFloat(max(0, subviews.count - 1)) }

    private func heights(_ subviews: Subviews, width: CGFloat, offered: CGFloat?, _ cache: inout Sizes) -> [CGFloat] {
        let grows = subviews.map { $0[Grow.self] }
        let wanted = sizes(subviews, .init(width: width, height: nil), &cache).map(\.height)
        guard let offered, offered.isFinite else { return wanted }
        let least = sizes(subviews, .init(width: width, height: 0), &cache).map(\.height)
        return share(offered - gaps(subviews), grows: grows, wanted: wanted, least: least)
    }
    private func widths(_ subviews: Subviews, offered: CGFloat?, _ cache: inout Sizes) -> [CGFloat] {
        let grows = subviews.map { $0[Grow.self] }
        let wanted = sizes(subviews, .unspecified, &cache).map(\.width)
        guard let offered, offered.isFinite else { return wanted }
        let least = sizes(subviews, .init(width: 0, height: nil), &cache).map(\.width)
        return share(offered - gaps(subviews), grows: grows, wanted: wanted, least: least)
    }

    private func sizes(_ subviews: Subviews, _ proposal: ProposedViewSize, _ cache: inout Sizes) -> [CGSize] {
        if let known = cache.known.first(where: { $0.offer == proposal }) { return known.sizes }
        let sizes = subviews.map { $0.sizeThatFits(proposal) }
        cache.known.append((proposal, sizes))
        return sizes
    }

    private func share(_ room: CGFloat, grows: [Double], wanted: [CGFloat], least: [CGFloat]) -> [CGFloat] {
        let all = grows.indices
        var sizes = all.map { grows[$0] > 0 ? least[$0] : max(wanted[$0], least[$0]) }
        let short = sizes.reduce(0, +) - room
        if short > 0 {
            let give = all.map { sizes[$0] - least[$0] }, most = give.reduce(0, +)
            guard most > 0 else { return sizes }
            return all.map { sizes[$0] - give[$0] * min(1, short / most) }
        }
        // A view whose share is less than its smallest size keeps that size, and the others share what is left.
        var open = all.filter { grows[$0] > 0 }
        while !open.isEmpty {
            let taken: CGFloat = all.filter { !open.contains($0) }.map { sizes[$0] }.reduce(0, +)
            let spare = room - taken
            let parts: Double = open.map { grows[$0] }.reduce(0, +)
            let tight = open.filter { spare * grows[$0] / parts < least[$0] }
            if tight.isEmpty {
                for i in open { sizes[i] = spare * grows[i] / parts }
                break
            }
            open.removeAll { tight.contains($0) }
        }
        return sizes
    }

    private func baselineBox(_ subviews: Subviews, _ widths: [CGFloat]) -> (ascent: CGFloat, height: CGFloat) {
        let boxes = zip(subviews, widths).map { $0.dimensions(in: .init(width: $1, height: nil)) }
        let ascent = boxes.map { $0[.firstTextBaseline] }.max() ?? 0
        return (ascent, ascent + (boxes.map { $0.height - $0[.firstTextBaseline] }.max() ?? 0))
    }
}

/// Side by side, going on to a new line when there is no more room.
struct Wrap: Layout {
    let gap: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout Void) -> CGSize {
        let lines = self.lines(subviews, width: proposal.width ?? .infinity)
        let widths: [CGFloat] = lines.map { line in
            let words: CGFloat = line.map(\.size.width).reduce(0, +)
            return words + gap * CGFloat(line.count - 1)
        }
        let heights: CGFloat = lines.map { height($0) }.reduce(0, +)
        let between: CGFloat = gap * CGFloat(max(0, lines.count - 1))
        return CGSize(width: proposal.width ?? widths.max() ?? 0, height: heights + between)
    }
    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout Void) {
        var y = bounds.minY
        for line in lines(subviews, width: bounds.width) {
            var x = bounds.minX
            for item in line {
                item.view.place(at: CGPoint(x: x, y: y), proposal: .init(item.size))
                x += item.size.width + gap
            }
            y += height(line) + gap
        }
    }
    private typealias Item = (view: LayoutSubview, size: CGSize)
    private func height(_ line: [Item]) -> CGFloat { line.map(\.size.height).max() ?? 0 }
    private func lines(_ subviews: Subviews, width: CGFloat) -> [[Item]] {
        var lines: [[Item]] = [], used: CGFloat = 0
        for view in subviews {
            var size = view.sizeThatFits(.unspecified)
            if size.width > width { size = view.sizeThatFits(.init(width: width, height: nil)) }
            if lines.isEmpty || used + gap + size.width > width {
                lines.append([(view, size)])
                used = size.width
            } else {
                lines[lines.count - 1].append((view, size))
                used += gap + size.width
            }
        }
        return lines
    }
}

/// A view's share of the spare room, 0 for as big as it needs.
struct Grow: LayoutValueKey {
    static let defaultValue: Double = 0
}
