import SwiftUI

struct PhotosView: View {
    let n: PhotosNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live

    var body: some View {
        let rows = live.rows(n.items)
        if rows.isEmpty {
            if let empty = n.empty {
                Text(live[empty]).font(TypeRole.detail.font).foregroundStyle(Palette.textMuted).frame(maxWidth: .infinity, minHeight: Touch.least, alignment: .leading)
            }
        } else if live[n.large] {
            VStack(spacing: Space.s.points) {
                ForEach(rows) { PhotoView(id: $0.id, says: $0.title, whole: true) }
            }
        } else {
            LazyVGrid(columns: [GridItem(.adaptive(minimum: 88), spacing: Space.s.points)], spacing: Space.m.points) {
                ForEach(rows) { row in
                    Button { if let action = n.action { model.act(action.with("id", .text(row.id))) } } label: {
                        VStack(alignment: .leading, spacing: Space.xs.points) {
                            PhotoView(id: row.id, says: "", whole: false)
                            Text(row.title).font(TypeRole.label.font).foregroundStyle(Palette.textSecondary).lineLimit(1)
                        }
                        .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityElement(children: .combine)
                    .accessibilityAddTraits(.isButton)
                }
            }
            .padding(.vertical, Space.xs.points)
        }
    }
}

private struct PhotoView: View {
    let id: String
    let says: String
    /// All of it, as large as there is room for. If not, a square from its middle.
    let whole: Bool
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.displayScale) private var scale
    @State private var picture: UIImage?
    @State private var missing = false

    var body: some View {
        Group {
            if whole, let picture {
                Image(uiImage: picture).resizable().scaledToFit().frame(maxHeight: 520).frame(maxWidth: .infinity)
            } else {
                Palette.surfaceSunken
                    .aspectRatio(whole ? 4 / 3 : 1, contentMode: .fit)
                    .overlay {
                        if let picture {
                            Image(uiImage: picture).resizable().scaledToFill()
                        } else if missing {
                            VStack(spacing: Space.xs.points) {
                                Image(systemName: IconName.photo.symbol)
                                Text(live.words(.photoElsewhere)).font(TypeRole.label.font).multilineTextAlignment(.center)
                            }
                            .foregroundStyle(Palette.textMuted)
                            .padding(Space.xs.points)
                        }
                    }
            }
        }
        .clipShape(.rect(cornerRadius: Radius.control))
        .accessibilityLabel(says)
        .task(id: "\(id) \(model.photosKept)") {
            if picture == nil { picture = await PhotoFiles.open(id, pixels: Int((whole ? 800 : 240) * scale)) }
            missing = picture == nil
        }
    }
}
