// Generated from design/. Change it there, then run `npm run generate`.

import Foundation
import Observation

enum Tone: String, Decodable { case plain; case secondary; case muted; case accent; case good; case near; case off }
enum Space: String, Decodable { case `none`; case xs; case s; case m; case l; case xl }
enum IconName: String, Decodable {
    case home = "home"
    case sweep = "sweep"
    case tune = "tune"
    case check = "check"
    case octave = "octave"
    case client = "client"
    case settings = "settings"
    case piano = "piano"
    case previous = "previous"
    case next = "next"
    case skip = "skip"
    case mic = "mic"
    case recording = "recording"
    case lock = "lock"
    case unlock = "unlock"
    case play = "play"
    case stop = "stop"
    case add = "add"
    case share = "share"
    case more = "more"
    case restart = "restart"
    case close = "close"
    case down = "down"
    case checkMark = "check_mark"
    case warning = "warning"
    case info = "info"
    case methods = "methods"
    case plan = "plan"
    case move = "move"
    case history = "history"
    case test = "test"
    case selfCheck = "selfCheck"
    case present = "present"
    case larger = "larger"
    case smaller = "smaller"
    case whole = "whole"
    case gift = "gift"
    case account = "account"
    case people = "people"
    case person = "person"
    case calendar = "calendar"
    case activity = "activity"
    case note = "note"
    case edit = "edit"
    case money = "money"
    case invoice = "invoice"
    case estimate = "estimate"
    case `repeat` = "repeat"
    case copy = "copy"
    case undo = "undo"
    case remind = "remind"
    case report = "report"
    case price = "price"
    case discount = "discount"
    case payPlan = "payPlan"
    case wallet = "wallet"
    case shop = "shop"
    case preview = "preview"
    case `open` = "open"
    case camera = "camera"
    case photo = "photo"
}
enum ScreenId: String, Decodable, Identifiable {
    case account = "account"
    case activity = "activity"
    case addressLists = "addressLists"
    case advanced = "advanced"
    case card = "card"
    case check = "check"
    case checks = "checks"
    case client = "client"
    case clientEdit = "clientEdit"
    case clientInfo = "clientInfo"
    case clients = "clients"
    case due = "due"
    case earnings = "earnings"
    case estimate = "estimate"
    case estimates = "estimates"
    case inspection = "inspection"
    case invoice = "invoice"
    case invoiceAdd = "invoiceAdd"
    case invoiceLine = "invoiceLine"
    case invoicePage = "invoicePage"
    case lastTuning = "lastTuning"
    case methods = "methods"
    case moveStrikes = "moveStrikes"
    case newPiano = "newPiano"
    case newPianos = "newPianos"
    case news = "news"
    case nudge = "nudge"
    case octave = "octave"
    case part = "part"
    case pastWork = "pastWork"
    case pay = "pay"
    case payPart = "payPart"
    case payPlan = "payPlan"
    case paying = "paying"
    case payment = "payment"
    case photo = "photo"
    case piano = "piano"
    case pianoSettings = "pianoSettings"
    case pianos = "pianos"
    case pitchRaise = "pitchRaise"
    case plan = "plan"
    case price = "price"
    case prices = "prices"
    case recording = "recording"
    case refund = "refund"
    case reminder = "reminder"
    case `repeat` = "repeat"
    case repeats = "repeats"
    case report = "report"
    case selfCheck = "selfCheck"
    case settings = "settings"
    case shop = "shop"
    case steps = "steps"
    case stiffness = "stiffness"
    case sweep = "sweep"
    case temperament = "temperament"
    case testPiano = "testPiano"
    case today = "today"
    case tune = "tune"
    case visit = "visit"
    var id: String { rawValue }
}
enum DrawingName: String, Decodable, CaseIterable {
    case meter = "meter"
    case trace = "trace"
    case beatWave = "beatWave"
    case traceBig = "traceBig"
    case beatWaveBig = "beatWaveBig"
    case stiffness = "stiffness"
    case keyboard = "keyboard"
    case tuneCurve = "tuneCurve"
    case timeChart = "timeChart"
    case sweepKeyboard = "sweepKeyboard"
    case inharmonicity = "inharmonicity"
    case sweepCurve = "sweepCurve"
    case checkWave = "checkWave"
    case checkGauge = "checkGauge"
    case checkChart = "checkChart"
    case octaveScale = "octaveScale"
    case octaveWave = "octaveWave"
    case octaveKeys = "octaveKeys"
    case clientPlot = "clientPlot"
    case clientKeyboard = "clientKeyboard"
    case methodCurves = "methodCurves"
    case temperamentCurves = "temperamentCurves"
    case raiseCurves = "raiseCurves"
    case lastTuning = "lastTuning"
    case level = "level"
    case waveform = "waveform"
    case filtered = "filtered"
    case spectrum = "spectrum"
    case spectrogram = "spectrogram"
    case partials = "partials"
    case onsets = "onsets"
    case selfCheckKeyboard = "selfCheckKeyboard"
    case pianoParts = "pianoParts"
    case earnings = "earnings"
    case invoicePage = "invoicePage"
    case payCode = "payCode"
}
enum RowAlign: String, Decodable { case center; case top; case baseline }
enum TextStyle: String, Decodable { case title; case headline; case body; case detail; case label }
enum TextAlign: String, Decodable { case start; case center }
enum ButtonRole: String, Decodable { case primary; case secondary; case quiet; case destructive }
enum ChoiceStyle: String, Decodable { case segmented; case menu; case list; case tiles }
enum TextFieldKind: String, Decodable { case plain; case name; case phone; case email; case address; case code; case search }
enum DrawingHeight: String, Decodable { case strip; case short; case medium; case tall; case fill }

struct Row: Decodable, Identifiable, Equatable {
    let id: String
    let title: String
    let detail: String
    let trailing: String
    let tone: Tone
    let badge: String
    let selected: Bool
    let heading: Bool
}
struct Option: Decodable, Identifiable, Equatable {
    let id: String
    let title: String
    let detail: String?
}
/// The name of a text. What it says in the person's language comes from the core.
struct Named: Decodable { let text: String }
/// The texts the app itself asks for.
enum AppText: String {
    case back = "app-back"
    case close = "app-close"
    case waiting = "app-waiting"
    case done = "app-done"
    case choose = "app-choose"
    case photoElsewhere = "app-photo-elsewhere"
    case clear = "app-clear"
    case `open` = "app-open"
    case folded = "app-folded"
    case controls = "app-controls"
    case screens = "app-screens"
    case more = "app-more"
    case larger = "app-larger"
    case smaller = "app-smaller"
    case whole = "app-whole"
    case largerShort = "app-larger-short"
    case smallerShort = "app-smaller-short"
    case graphs = "app-graphs"
    case page = "app-page"
}

enum StateKey: String, Decodable {
    case appMicOn = "app.micOn"
    case appMicTitle = "app.micTitle"
    case appMicIcon = "app.micIcon"
    case appNotice = "app.notice"
    case appHasNotice = "app.hasNotice"
    case appTestPiano = "app.testPiano"
    case todayDate = "today.date"
    case todayIsWorking = "today.isWorking"
    case todayVisit = "today.visit"
    case todayStruck = "today.struck"
    case todayPianos = "today.pianos"
    case todayDue = "today.due"
    case todayUnpaid = "today.unpaid"
    case todayHasUnpaid = "today.hasUnpaid"
    case todayReady = "today.ready"
    case todayHasReady = "today.hasReady"
    case todayLately = "today.lately"
    case todayHasLately = "today.hasLately"
    case pianosList = "pianos.list"
    case pianosSearch = "pianos.search"
    case pianosHasMany = "pianos.hasMany"
    case pianoName = "piano.name"
    case pianoVisit = "piano.visit"
    case pianoList = "piano.list"
    case pianoSearch = "piano.search"
    case pianoHasMany = "piano.hasMany"
    case pianoCanGoOn = "piano.canGoOn"
    case pianoNewName = "piano.newName"
    case pianoNewPlainLow = "piano.newPlainLow"
    case pianoNewPlainLowOptions = "piano.newPlainLowOptions"
    case pianoRename = "piano.rename"
    case pianoA4 = "piano.a4"
    case pianoStrings = "piano.strings"
    case pianoPlainLow = "piano.plainLow"
    case pianoPlainLowOptions = "piano.plainLowOptions"
    case pianoVisitInfo = "piano.visitInfo"
    case pianoAskNewVisit = "piano.askNewVisit"
    case pianoWrongPiano = "piano.wrongPiano"
    case pianoHasWrongPiano = "piano.hasWrongPiano"
    case pianoMoveIntro = "piano.moveIntro"
    case pianoMoveGroups = "piano.moveGroups"
    case pianoMoveTo = "piano.moveTo"
    case pianoMoveToOptions = "piano.moveToOptions"
    case pianoCanMove = "piano.canMove"
    case clientsNone = "clients.none"
    case clientsHas = "clients.has"
    case clientsSearch = "clients.search"
    case clientsList = "clients.list"
    case clientsTitle = "clients.title"
    case clientsWays = "clients.ways"
    case clientsNote = "clients.note"
    case clientsPianos = "clients.pianos"
    case clientsVisits = "clients.visits"
    case clientsInvoices = "clients.invoices"
    case clientsEstimates = "clients.estimates"
    case clientsHasEstimates = "clients.hasEstimates"
    case clientsRepeats = "clients.repeats"
    case clientsHasRepeats = "clients.hasRepeats"
    case clientsFormTitle = "clients.formTitle"
    case clientsIsNew = "clients.isNew"
    case clientsCanAdd = "clients.canAdd"
    case clientsName = "clients.name"
    case clientsPhone = "clients.phone"
    case clientsEmail = "clients.email"
    case clientsAddress = "clients.address"
    case clientsAddressRows = "clients.addressRows"
    case clientsFormNote = "clients.formNote"
    case clientsCanDelete = "clients.canDelete"
    case clientsAskDelete = "clients.askDelete"
    case pastAsks = "past.asks"
    case pastText = "past.text"
    case pastProblem = "past.problem"
    case pastHasProblem = "past.hasProblem"
    case pastHas = "past.has"
    case pastSummary = "past.summary"
    case pastMore = "past.more"
    case pastHasMore = "past.hasMore"
    case pastRows = "past.rows"
    case pastTrouble = "past.trouble"
    case pastHasTrouble = "past.hasTrouble"
    case pastCanAdd = "past.canAdd"
    case pastAdd = "past.add"
    case pastDone = "past.done"
    case pastHasDone = "past.hasDone"
    case pastBefore = "past.before"
    case pastHasBefore = "past.hasBefore"
    case pastAskUndo = "past.askUndo"
    case pastUndo = "past.undo"
    case cardTitle = "card.title"
    case cardSubtitle = "card.subtitle"
    case cardDue = "card.due"
    case cardStartTitle = "card.startTitle"
    case cardVisitTitle = "card.visitTitle"
    case cardCanLook = "card.canLook"
    case cardClient = "card.client"
    case cardClientOptions = "card.clientOptions"
    case cardNewClient = "card.newClient"
    case cardHasClient = "card.hasClient"
    case cardMaker = "card.maker"
    case cardSerial = "card.serial"
    case cardYear = "card.year"
    case cardPlace = "card.place"
    case cardEvery = "card.every"
    case cardEveryOptions = "card.everyOptions"
    case cardTunedBefore = "card.tunedBefore"
    case cardNext = "card.next"
    case cardHasPhotos = "card.hasPhotos"
    case cardPhotos = "card.photos"
    case cardVisits = "card.visits"
    case serviceTitle = "service.title"
    case serviceSubtitle = "service.subtitle"
    case serviceSummary = "service.summary"
    case serviceStruck = "service.struck"
    case serviceTuneTitle = "service.tuneTitle"
    case serviceCanTune = "service.canTune"
    case serviceClient = "service.client"
    case serviceHasClient = "service.hasClient"
    case serviceNote = "service.note"
    case serviceTuned = "service.tuned"
    case servicePhotos = "service.photos"
    case serviceInvoiced = "service.invoiced"
    case serviceNotInvoiced = "service.notInvoiced"
    case serviceEstimates = "service.estimates"
    case serviceHasEstimates = "service.hasEstimates"
    case serviceCanPay = "service.canPay"
    case serviceInvoice = "service.invoice"
    case invoiceTitle = "invoice.title"
    case invoiceSubtitle = "invoice.subtitle"
    case invoiceClient = "invoice.client"
    case invoiceClientOptions = "invoice.clientOptions"
    case invoiceNameless = "invoice.nameless"
    case invoiceBig = "invoice.big"
    case invoiceBigTitle = "invoice.bigTitle"
    case invoiceStanding = "invoice.standing"
    case invoiceTone = "invoice.tone"
    case invoiceIsChanged = "invoice.isChanged"
    case invoiceLines = "invoice.lines"
    case invoiceSums = "invoice.sums"
    case invoiceHasSums = "invoice.hasSums"
    case invoicePlan = "invoice.plan"
    case invoiceHasPlan = "invoice.hasPlan"
    case invoiceNoPlan = "invoice.noPlan"
    case invoicePlanDetail = "invoice.planDetail"
    case invoiceCanRepeat = "invoice.canRepeat"
    case invoiceRepeatTitle = "invoice.repeatTitle"
    case invoiceHasPaid = "invoice.hasPaid"
    case invoicePayments = "invoice.payments"
    case invoiceCanEdit = "invoice.canEdit"
    case invoiceCanShare = "invoice.canShare"
    case invoiceShareTitle = "invoice.shareTitle"
    case invoiceCanPay = "invoice.canPay"
    case invoiceCanRemind = "invoice.canRemind"
    case invoicePageTitle = "invoice.pageTitle"
    case invoiceNumber = "invoice.number"
    case invoiceOn = "invoice.on"
    case invoiceDue = "invoice.due"
    case invoiceNote = "invoice.note"
    case invoiceCanDelete = "invoice.canDelete"
    case invoiceCanCancel = "invoice.canCancel"
    case invoiceAskDelete = "invoice.askDelete"
    case invoiceAskCancel = "invoice.askCancel"
    case invoiceIsCancelled = "invoice.isCancelled"
    case itemsTitle = "items.title"
    case itemsSearch = "items.search"
    case itemsHasMany = "items.hasMany"
    case itemsList = "items.list"
    case itemsCanTakeOff = "items.canTakeOff"
    case lineTitle = "line.title"
    case lineIsItem = "line.isItem"
    case lineIsOff = "line.isOff"
    case lineText = "line.text"
    case lineCount = "line.count"
    case lineEach = "line.each"
    case lineAmount = "line.amount"
    case lineUnit = "line.unit"
    case lineStep = "line.step"
    case lineHasTax = "line.hasTax"
    case lineTaxed = "line.taxed"
    case lineOffKind = "line.offKind"
    case lineOffPercent = "line.offPercent"
    case lineOffFixed = "line.offFixed"
    case lineOffRate = "line.offRate"
    case lineOffAmount = "line.offAmount"
    case lineCanKeep = "line.canKeep"
    case payPlanTotal = "payPlan.total"
    case payPlanKind = "payPlan.kind"
    case payPlanKindOptions = "payPlan.kindOptions"
    case payPlanHasParts = "payPlan.hasParts"
    case payPlanParts = "payPlan.parts"
    case payPlanCanAdd = "payPlan.canAdd"
    case payPlanIsEstimate = "payPlan.isEstimate"
    case payPlanIsOver = "payPlan.isOver"
    case payPartTitle = "payPart.title"
    case payPartComesTo = "payPart.comesTo"
    case payPartIsRest = "payPart.isRest"
    case payPartIsOwn = "payPart.isOwn"
    case payPartKind = "payPart.kind"
    case payPartPercent = "payPart.percent"
    case payPartFixed = "payPart.fixed"
    case payPartRate = "payPart.rate"
    case payPartAmount = "payPart.amount"
    case payPartUnit = "payPart.unit"
    case payPartStep = "payPart.step"
    case payPartDue = "payPart.due"
    case estimatesNone = "estimates.none"
    case estimatesHas = "estimates.has"
    case estimatesSummary = "estimates.summary"
    case estimatesHasMany = "estimates.hasMany"
    case estimatesSearch = "estimates.search"
    case estimatesOpen = "estimates.open"
    case estimatesOver = "estimates.over"
    case estimatesHasOver = "estimates.hasOver"
    case estimateTitle = "estimate.title"
    case estimateTotal = "estimate.total"
    case estimateStanding = "estimate.standing"
    case estimateTone = "estimate.tone"
    case estimateUntil = "estimate.until"
    case estimateIsChanged = "estimate.isChanged"
    case estimateCanEdit = "estimate.canEdit"
    case estimateCanSend = "estimate.canSend"
    case estimateCanSendAgain = "estimate.canSendAgain"
    case estimateCanAccept = "estimate.canAccept"
    case estimateCanAcceptEarly = "estimate.canAcceptEarly"
    case estimateCanDecline = "estimate.canDecline"
    case estimateCanReopen = "estimate.canReopen"
    case estimateCanInvoice = "estimate.canInvoice"
    case estimateIsInvoiced = "estimate.isInvoiced"
    case estimateInvoice = "estimate.invoice"
    case estimateCanDelete = "estimate.canDelete"
    case estimateAskDelete = "estimate.askDelete"
    case repeatsNone = "repeats.none"
    case repeatsHas = "repeats.has"
    case repeatsSummary = "repeats.summary"
    case repeatsList = "repeats.list"
    case repeatsReady = "repeats.ready"
    case repeatsHasReady = "repeats.hasReady"
    case repeatTotal = "repeat.total"
    case repeatStanding = "repeat.standing"
    case repeatTone = "repeat.tone"
    case repeatEvery = "repeat.every"
    case repeatEveryOptions = "repeat.everyOptions"
    case repeatNext = "repeat.next"
    case repeatUntil = "repeat.until"
    case repeatIsReady = "repeat.isReady"
    case repeatCanMakeEarly = "repeat.canMakeEarly"
    case repeatIsStopped = "repeat.isStopped"
    case repeatCanStop = "repeat.canStop"
    case repeatMade = "repeat.made"
    case repeatHasMade = "repeat.hasMade"
    case repeatCanDelete = "repeat.canDelete"
    case repeatAskDelete = "repeat.askDelete"
    case nudgeTitle = "nudge.title"
    case nudgeSubtitle = "nudge.subtitle"
    case nudgeText = "nudge.text"
    case nudgeLetter = "nudge.letter"
    case nudgeWays = "nudge.ways"
    case paySubtitle = "pay.subtitle"
    case payUnit = "pay.unit"
    case payStep = "pay.step"
    case payTotal = "pay.total"
    case payTotalDetail = "pay.totalDetail"
    case payIsOpen = "pay.isOpen"
    case payIsPart = "pay.isPart"
    case payIsQuick = "pay.isQuick"
    case payItem = "pay.item"
    case payItemOptions = "pay.itemOptions"
    case payHasPrice = "pay.hasPrice"
    case payPrice = "pay.price"
    case payClient = "pay.client"
    case payClientOptions = "pay.clientOptions"
    case payHasOpenInvoices = "pay.hasOpenInvoices"
    case payOpenInvoices = "pay.openInvoices"
    case payAmount = "pay.amount"
    case payRest = "pay.rest"
    case payHasTips = "pay.hasTips"
    case payTip = "pay.tip"
    case payTipOptions = "pay.tipOptions"
    case payHasOwnTip = "pay.hasOwnTip"
    case payOwnTip = "pay.ownTip"
    case payCanPickWay = "pay.canPickWay"
    case payHow = "pay.how"
    case payHowOptions = "pay.howOptions"
    case payHasCash = "pay.hasCash"
    case payGiven = "pay.given"
    case payGivenOptions = "pay.givenOptions"
    case payHasOwnGiven = "pay.hasOwnGiven"
    case payOwnGiven = "pay.ownGiven"
    case payHasChange = "pay.hasChange"
    case payChange = "pay.change"
    case payHasCode = "pay.hasCode"
    case payCodeTitle = "pay.codeTitle"
    case payNeedsVenmo = "pay.needsVenmo"
    case payHasNote = "pay.hasNote"
    case payNote = "pay.note"
    case payCanDone = "pay.canDone"
    case payDoneTitle = "pay.doneTitle"
    case payIsDone = "pay.isDone"
    case payDoneWord = "pay.doneWord"
    case payDoneText = "pay.doneText"
    case paymentTitle = "payment.title"
    case paymentIsIn = "payment.isIn"
    case paymentIsBack = "payment.isBack"
    case paymentAmount = "payment.amount"
    case paymentTip = "payment.tip"
    case paymentFee = "payment.fee"
    case paymentUnit = "payment.unit"
    case paymentStep = "payment.step"
    case paymentHow = "payment.how"
    case paymentHowOptions = "payment.howOptions"
    case paymentOn = "payment.on"
    case paymentNote = "payment.note"
    case paymentCanGiveBack = "payment.canGiveBack"
    case refundAmount = "refund.amount"
    case refundUnit = "refund.unit"
    case refundStep = "refund.step"
    case refundHow = "refund.how"
    case refundHowOptions = "refund.howOptions"
    case refundNote = "refund.note"
    case refundMost = "refund.most"
    case refundCanDone = "refund.canDone"
    case refundDoneTitle = "refund.doneTitle"
    case earningsSummary = "earnings.summary"
    case earningsNone = "earnings.none"
    case earningsHas = "earnings.has"
    case earningsMonth = "earnings.month"
    case earningsYearTitle = "earnings.yearTitle"
    case earningsYear = "earnings.year"
    case earningsOwed = "earnings.owed"
    case earningsOwedDetail = "earnings.owedDetail"
    case earningsOwedTone = "earnings.owedTone"
    case earningsShow = "earnings.show"
    case earningsHasMany = "earnings.hasMany"
    case earningsSearch = "earnings.search"
    case earningsList = "earnings.list"
    case earningsEmpty = "earnings.empty"
    case earningsReady = "earnings.ready"
    case earningsHasReady = "earnings.hasReady"
    case earningsCanRemind = "earnings.canRemind"
    case earningsRemind = "earnings.remind"
    case earningsRefused = "earnings.refused"
    case reportPeriod = "report.period"
    case reportPeriodOptions = "report.periodOptions"
    case reportTaken = "report.taken"
    case reportBefore = "report.before"
    case reportSums = "report.sums"
    case reportWays = "report.ways"
    case reportItems = "report.items"
    case reportInvoiced = "report.invoiced"
    case reportHasItems = "report.hasItems"
    case reportCanExport = "report.canExport"
    case shopName = "shop.name"
    case shopAddress = "shop.address"
    case shopAddressRows = "shop.addressRows"
    case shopPhone = "shop.phone"
    case shopEmail = "shop.email"
    case shopTaxNumber = "shop.taxNumber"
    case shopTax = "shop.tax"
    case shopTaxRate = "shop.taxRate"
    case shopHasTax = "shop.hasTax"
    case shopTerms = "shop.terms"
    case shopTermsOptions = "shop.termsOptions"
    case shopHowToPay = "shop.howToPay"
    case shopPaying = "shop.paying"
    case shopCanVenmo = "shop.canVenmo"
    case shopVenmo = "shop.venmo"
    case shopVenmoWrong = "shop.venmoWrong"
    case shopHasVenmo = "shop.hasVenmo"
    case shopVenmoBusiness = "shop.venmoBusiness"
    case shopTips = "shop.tips"
    case shopTipsOptions = "shop.tipsOptions"
    case shopCurrency = "shop.currency"
    case shopCurrencyOptions = "shop.currencyOptions"
    case shopPrices = "shop.prices"
    case shopPricesDetail = "shop.pricesDetail"
    case shopPriceName = "shop.priceName"
    case shopPriceAmount = "shop.priceAmount"
    case shopPriceUnit = "shop.priceUnit"
    case shopPriceStep = "shop.priceStep"
    case shopPriceTaxed = "shop.priceTaxed"
    case shopPriceUsual = "shop.priceUsual"
    case inspectionSummary = "inspection.summary"
    case inspectionFinish = "inspection.finish"
    case inspectionCanFinish = "inspection.canFinish"
    case inspectionHasMeasured = "inspection.hasMeasured"
    case inspectionNotMeasured = "inspection.notMeasured"
    case inspectionMeasured = "inspection.measured"
    case inspectionParts = "inspection.parts"
    case partTitle = "part.title"
    case partSubtitle = "part.subtitle"
    case partHow = "part.how"
    case partHowOptions = "part.howOptions"
    case partAgainst = "part.against"
    case partHasAgainst = "part.hasAgainst"
    case partNote = "part.note"
    case partPhotos = "part.photos"
    case photoCamera = "photo.camera"
    case photoTrouble = "photo.trouble"
    case photoHasTrouble = "photo.hasTrouble"
    case photoTitle = "photo.title"
    case photoSubtitle = "photo.subtitle"
    case photoOne = "photo.one"
    case photoNote = "photo.note"
    case photoPart = "photo.part"
    case photoPartOptions = "photo.partOptions"
    case photoAskDelete = "photo.askDelete"
    case dueSummary = "due.summary"
    case dueNone = "due.none"
    case dueHas = "due.has"
    case dueList = "due.list"
    case dueSoon = "due.soon"
    case dueCanRemind = "due.canRemind"
    case dueRemind = "due.remind"
    case dueRefused = "due.refused"
    case dueUsual = "due.usual"
    case dueUsualOptions = "due.usualOptions"
    case dueTitle = "due.title"
    case dueSubtitle = "due.subtitle"
    case dueText = "due.text"
    case dueLetter = "due.letter"
    case dueWays = "due.ways"
    case dueLaterOptions = "due.laterOptions"
    case dueLater = "due.later"
    case activityTitle = "activity.title"
    case activityList = "activity.list"
    case tuneWord = "tune.word"
    case tuneWhy = "tune.why"
    case tuneTone = "tune.tone"
    case tuneStrong = "tune.strong"
    case tuneProgress = "tune.progress"
    case tuneLetter = "tune.letter"
    case tuneAccidental = "tune.accidental"
    case tuneOctave = "tune.octave"
    case tuneNoteTone = "tune.noteTone"
    case tuneCents = "tune.cents"
    case tuneCentsTone = "tune.centsTone"
    case tuneCentsDetail = "tune.centsDetail"
    case tuneFollowing = "tune.following"
    case tuneUnison = "tune.unison"
    case tuneUnisonTone = "tune.unisonTone"
    case tuneTarget = "tune.target"
    case tuneRing = "tune.ring"
    case tuneWave = "tune.wave"
    case tuneWaveDetail = "tune.waveDetail"
    case tuneIsTrace = "tune.isTrace"
    case tuneIsBeats = "tune.isBeats"
    case tuneLocked = "tune.locked"
    case tuneLockTitle = "tune.lockTitle"
    case tuneLockIcon = "tune.lockIcon"
    case tuneKeysSummary = "tune.keysSummary"
    case tuneGraph = "tune.graph"
    case tuneGraphBig = "tune.graphBig"
    case tuneGraphZoomed = "tune.graphZoomed"
    case tuneCurveDetail = "tune.curveDetail"
    case tuneKeyDetail = "tune.keyDetail"
    case tuneTimeDetail = "tune.timeDetail"
    case tuneSpectrumDetail = "tune.spectrumDetail"
    case tunePartialsDetail = "tune.partialsDetail"
    case tuneStiffnessDetail = "tune.stiffnessDetail"
    case tuneSoundDetail = "tune.soundDetail"
    case tuneFilteredDetail = "tune.filteredDetail"
    case tuneRisesDetail = "tune.risesDetail"
    case tuneDecisionsDetail = "tune.decisionsDetail"
    case tuneTraceDetail = "tune.traceDetail"
    case tuneBeatsDetail = "tune.beatsDetail"
    case tuneHistory = "tune.history"
    case tuneBanner = "tune.banner"
    case tuneBannerButton = "tune.bannerButton"
    case tuneBannerTone = "tune.bannerTone"
    case tuneHasBanner = "tune.hasBanner"
    case tuneNeedsSweep = "tune.needsSweep"
    case tuneIsOpen = "tune.isOpen"
    case tuneSweepWhy = "tune.sweepWhy"
    case tuneSweepButton = "tune.sweepButton"
    case tuneCheckTitle = "tune.checkTitle"
    case tuneHasCheck = "tune.hasCheck"
    case tuneStep = "tune.step"
    case tuneHasStep = "tune.hasStep"
    case tuneDecisions = "tune.decisions"
    case sweepPass = "sweep.pass"
    case sweepCount = "sweep.count"
    case sweepTime = "sweep.time"
    case sweepPerKey = "sweep.perKey"
    case sweepKey = "sweep.key"
    case sweepKeyState = "sweep.keyState"
    case sweepKeyTone = "sweep.keyTone"
    case sweepPartials = "sweep.partials"
    case sweepStiffness = "sweep.stiffness"
    case sweepFit = "sweep.fit"
    case sweepTries = "sweep.tries"
    case sweepMessage = "sweep.message"
    case sweepMessageTone = "sweep.messageTone"
    case sweepStiffnessTitle = "sweep.stiffnessTitle"
    case sweepCurveTitle = "sweep.curveTitle"
    case sweepCurveState = "sweep.curveState"
    case sweepCurveTone = "sweep.curveTone"
    case sweepLocked = "sweep.locked"
    case sweepUnlocked = "sweep.unlocked"
    case sweepCanLock = "sweep.canLock"
    case sweepHasWeak = "sweep.hasWeak"
    case checkKey = "check.key"
    case checkKeyDetail = "check.keyDetail"
    case checkIntervals = "check.intervals"
    case checkInterval = "check.interval"
    case checkTitle = "check.title"
    case checkExpected = "check.expected"
    case checkHeard = "check.heard"
    case checkHeardTone = "check.heardTone"
    case checkSure = "check.sure"
    case checkVerdict = "check.verdict"
    case checkVerdictTone = "check.verdictTone"
    case checkOffBy = "check.offBy"
    case checkOffByShown = "check.offByShown"
    case checkSaved = "check.saved"
    case octaveName = "octave.name"
    case octaveWidth = "octave.width"
    case octaveWidthTone = "octave.widthTone"
    case octaveWidthDetail = "octave.widthDetail"
    case octaveStage = "octave.stage"
    case octaveStageTone = "octave.stageTone"
    case octaveVerdict = "octave.verdict"
    case octavePairs = "octave.pairs"
    case octaveGuide = "octave.guide"
    case octaveHas = "octave.has"
    case octaveNone = "octave.none"
    case octaveLog = "octave.log"
    case octaveTestKey = "octave.testKey"
    case octaveTestWidth = "octave.testWidth"
    case octaveTestWidthShown = "octave.testWidthShown"
    case clientTitle = "client.title"
    case clientSubtitle = "client.subtitle"
    case clientVisit = "client.visit"
    case clientVisits = "client.visits"
    case clientView = "client.view"
    case clientPresenting = "client.presenting"
    case clientWorking = "client.working"
    case clientAverageTitle = "client.averageTitle"
    case clientAverage = "client.average"
    case clientAverageDetail = "client.averageDetail"
    case clientWithin = "client.within"
    case clientWithinDetail = "client.withinDetail"
    case clientClean = "client.clean"
    case clientCleanDetail = "client.cleanDetail"
    case clientHas = "client.has"
    case clientNone = "client.none"
    case clientPlaying = "client.playing"
    case clientPlayTitle = "client.playTitle"
    case clientPlayIcon = "client.playIcon"
    case clientSelfTitle = "client.selfTitle"
    case clientSelfProgress = "client.selfProgress"
    case clientSelfKey = "client.selfKey"
    case clientSelfWhere = "client.selfWhere"
    case clientSelfMessage = "client.selfMessage"
    case clientSelfTone = "client.selfTone"
    case clientSelfRunning = "client.selfRunning"
    case clientSelfDone = "client.selfDone"
    case clientSelfResults = "client.selfResults"
    case clientSelfCanSend = "client.selfCanSend"
    case methodsCurve = "methods.curve"
    case methodsCurveOptions = "methods.curveOptions"
    case methodsCurveText = "methods.curveText"
    case methodsKeyboardFit = "methods.keyboardFit"
    case methodsKeyboardFitOptions = "methods.keyboardFitOptions"
    case methodsKeyboardFitText = "methods.keyboardFitText"
    case methodsStringFit = "methods.stringFit"
    case methodsStringFitOptions = "methods.stringFitOptions"
    case methodsStringFitText = "methods.stringFitText"
    case methodsShowSweep = "methods.showSweep"
    case methodsHasSweep = "methods.hasSweep"
    case methodsSweepDetail = "methods.sweepDetail"
    case methodsCurveName = "methods.curveName"
    case methodsChanged = "methods.changed"
    case planTemperament = "plan.temperament"
    case planTemperamentOptions = "plan.temperamentOptions"
    case planTemperamentName = "plan.temperamentName"
    case planTemperamentText = "plan.temperamentText"
    case planTemperamentGraph = "plan.temperamentGraph"
    case planTemperamentCents = "plan.temperamentCents"
    case planRaise = "plan.raise"
    case planRaiseOptions = "plan.raiseOptions"
    case planRaiseName = "plan.raiseName"
    case planRaiseText = "plan.raiseText"
    case planRaiseGraph = "plan.raiseGraph"
    case planRaiseOn = "plan.raiseOn"
    case planCap = "plan.cap"
    case planKind = "plan.kind"
    case planRaiseWarning = "plan.raiseWarning"
    case planHasRaiseWarning = "plan.hasRaiseWarning"
    case planOrder = "plan.order"
    case planOrderOptions = "plan.orderOptions"
    case planOrderText = "plan.orderText"
    case planChanged = "plan.changed"
    case stepsTitle = "steps.title"
    case stepsList = "steps.list"
    case lastHeadline = "last.headline"
    case lastSummary = "last.summary"
    case lastHas = "last.has"
    case lastNone = "last.none"
    case lastMethods = "last.methods"
    case settingsA4 = "settings.a4"
    case settingsCurve = "settings.curve"
    case settingsTemperament = "settings.temperament"
    case settingsTemperamentOptions = "settings.temperamentOptions"
    case settingsTheme = "settings.theme"
    case settingsLanguage = "settings.language"
    case settingsLanguageOptions = "settings.languageOptions"
    case settingsHasLanguages = "settings.hasLanguages"
    case settingsKeyNames = "settings.keyNames"
    case settingsKeyNamesOptions = "settings.keyNamesOptions"
    case settingsNewDetector = "settings.newDetector"
    case settingsNewPianos = "settings.newPianos"
    case settingsStorage = "settings.storage"
    case settingsVersion = "settings.version"
    case settingsScreens = "settings.screens"
    case settingsServer = "settings.server"
    case settingsAccountTitle = "settings.accountTitle"
    case settingsAccountText = "settings.accountText"
    case settingsSignedIn = "settings.signedIn"
    case settingsSignedOut = "settings.signedOut"
    case settingsCanSignIn = "settings.canSignIn"
    case settingsCanSync = "settings.canSync"
    case settingsFiles = "settings.files"
    case settingsMobileData = "settings.mobileData"
    case settingsAsksMobileData = "settings.asksMobileData"
    case settingsFilesOnly = "settings.filesOnly"
    case testKey = "test.key"
    case testKeyOptions = "test.keyOptions"
    case testStrings = "test.strings"
    case testOff = "test.off"
    case testOffShown = "test.offShown"
    case testSpread = "test.spread"
    case testSpreadShown = "test.spreadShown"
    case recordingSession = "recording.session"
    case recordingCondition = "recording.condition"
    case recordingParts = "recording.parts"
    case recordingTotal = "recording.total"
    case recordingRunning = "recording.running"
    case recordingIdle = "recording.idle"
    case recordingBig = "recording.big"
    case recordingHow = "recording.how"
    case recordingProgress = "recording.progress"
    case recordingMessage = "recording.message"
    case recordingMessageTone = "recording.messageTone"
    case recordingNeedsReady = "recording.needsReady"
    case recordingNeedsDone = "recording.needsDone"
    case newsUnread = "news.unread"
    case newsList = "news.list"
    case areasList = "areas.list"
}

/// Everything the core can show. One property for each value, so a view redraws only for what it reads.
@MainActor @Observable final class LiveState {
    var appMicOn: Bool = false
    var appMicTitle: String = ""
    var appMicIcon: IconName = .info
    var appNotice: String = ""
    var appHasNotice: Bool = false
    var appTestPiano: Bool = false
    var todayDate: String = ""
    var todayIsWorking: Bool = false
    var todayVisit: String = ""
    var todayStruck: String = ""
    var todayPianos: [Row] = []
    var todayDue: [Row] = []
    var todayUnpaid: [Row] = []
    var todayHasUnpaid: Bool = false
    var todayReady: [Row] = []
    var todayHasReady: Bool = false
    var todayLately: [Row] = []
    var todayHasLately: Bool = false
    var pianosList: [Row] = []
    var pianosSearch: String = ""
    var pianosHasMany: Bool = false
    var pianoName: String = ""
    var pianoVisit: String = ""
    var pianoList: [Row] = []
    var pianoSearch: String = ""
    var pianoHasMany: Bool = false
    var pianoCanGoOn: Bool = false
    var pianoNewName: String = ""
    var pianoNewPlainLow: String = ""
    var pianoNewPlainLowOptions: [Option] = []
    var pianoRename: String = ""
    var pianoA4: Double = 0
    var pianoStrings: String = ""
    var pianoPlainLow: String = ""
    var pianoPlainLowOptions: [Option] = []
    var pianoVisitInfo: String = ""
    var pianoAskNewVisit: Bool = false
    var pianoWrongPiano: String = ""
    var pianoHasWrongPiano: Bool = false
    var pianoMoveIntro: String = ""
    var pianoMoveGroups: [Row] = []
    var pianoMoveTo: String = ""
    var pianoMoveToOptions: [Option] = []
    var pianoCanMove: Bool = false
    var clientsNone: Bool = false
    var clientsHas: Bool = false
    var clientsSearch: String = ""
    var clientsList: [Row] = []
    var clientsTitle: String = ""
    var clientsWays: [Row] = []
    var clientsNote: String = ""
    var clientsPianos: [Row] = []
    var clientsVisits: [Row] = []
    var clientsInvoices: [Row] = []
    var clientsEstimates: [Row] = []
    var clientsHasEstimates: Bool = false
    var clientsRepeats: [Row] = []
    var clientsHasRepeats: Bool = false
    var clientsFormTitle: String = ""
    var clientsIsNew: Bool = false
    var clientsCanAdd: Bool = false
    var clientsName: String = ""
    var clientsPhone: String = ""
    var clientsEmail: String = ""
    var clientsAddress: String = ""
    var clientsAddressRows: [Row] = []
    var clientsFormNote: String = ""
    var clientsCanDelete: Bool = false
    var clientsAskDelete: Bool = false
    var pastAsks: Bool = false
    var pastText: String = ""
    var pastProblem: String = ""
    var pastHasProblem: Bool = false
    var pastHas: Bool = false
    var pastSummary: String = ""
    var pastMore: String = ""
    var pastHasMore: Bool = false
    var pastRows: [Row] = []
    var pastTrouble: [Row] = []
    var pastHasTrouble: Bool = false
    var pastCanAdd: Bool = false
    var pastAdd: String = ""
    var pastDone: String = ""
    var pastHasDone: Bool = false
    var pastBefore: [Row] = []
    var pastHasBefore: Bool = false
    var pastAskUndo: Bool = false
    var pastUndo: String = ""
    var cardTitle: String = ""
    var cardSubtitle: String = ""
    var cardDue: String = ""
    var cardStartTitle: String = ""
    var cardVisitTitle: String = ""
    var cardCanLook: Bool = false
    var cardClient: String = ""
    var cardClientOptions: [Option] = []
    var cardNewClient: String = ""
    var cardHasClient: Bool = false
    var cardMaker: String = ""
    var cardSerial: String = ""
    var cardYear: String = ""
    var cardPlace: String = ""
    var cardEvery: String = ""
    var cardEveryOptions: [Option] = []
    var cardTunedBefore: String = ""
    var cardNext: String = ""
    var cardHasPhotos: Bool = false
    var cardPhotos: [Row] = []
    var cardVisits: [Row] = []
    var serviceTitle: String = ""
    var serviceSubtitle: String = ""
    var serviceSummary: String = ""
    var serviceStruck: String = ""
    var serviceTuneTitle: String = ""
    var serviceCanTune: Bool = false
    var serviceClient: String = ""
    var serviceHasClient: Bool = false
    var serviceNote: String = ""
    var serviceTuned: Bool = false
    var servicePhotos: [Row] = []
    var serviceInvoiced: Bool = false
    var serviceNotInvoiced: Bool = false
    var serviceEstimates: [Row] = []
    var serviceHasEstimates: Bool = false
    var serviceCanPay: Bool = false
    var serviceInvoice: [Row] = []
    var invoiceTitle: String = ""
    var invoiceSubtitle: String = ""
    var invoiceClient: String = ""
    var invoiceClientOptions: [Option] = []
    var invoiceNameless: Bool = false
    var invoiceBig: String = ""
    var invoiceBigTitle: String = ""
    var invoiceStanding: String = ""
    var invoiceTone: Tone = .plain
    var invoiceIsChanged: Bool = false
    var invoiceLines: [Row] = []
    var invoiceSums: [Row] = []
    var invoiceHasSums: Bool = false
    var invoicePlan: [Row] = []
    var invoiceHasPlan: Bool = false
    var invoiceNoPlan: Bool = false
    var invoicePlanDetail: String = ""
    var invoiceCanRepeat: Bool = false
    var invoiceRepeatTitle: String = ""
    var invoiceHasPaid: Bool = false
    var invoicePayments: [Row] = []
    var invoiceCanEdit: Bool = false
    var invoiceCanShare: Bool = false
    var invoiceShareTitle: String = ""
    var invoiceCanPay: Bool = false
    var invoiceCanRemind: Bool = false
    var invoicePageTitle: String = ""
    var invoiceNumber: String = ""
    var invoiceOn: String = ""
    var invoiceDue: String = ""
    var invoiceNote: String = ""
    var invoiceCanDelete: Bool = false
    var invoiceCanCancel: Bool = false
    var invoiceAskDelete: Bool = false
    var invoiceAskCancel: Bool = false
    var invoiceIsCancelled: Bool = false
    var itemsTitle: String = ""
    var itemsSearch: String = ""
    var itemsHasMany: Bool = false
    var itemsList: [Row] = []
    var itemsCanTakeOff: Bool = false
    var lineTitle: String = ""
    var lineIsItem: Bool = false
    var lineIsOff: Bool = false
    var lineText: String = ""
    var lineCount: Double = 0
    var lineEach: Double = 0
    var lineAmount: String = ""
    var lineUnit: String = ""
    var lineStep: Double = 0
    var lineHasTax: Bool = false
    var lineTaxed: Bool = false
    var lineOffKind: String = ""
    var lineOffPercent: Bool = false
    var lineOffFixed: Bool = false
    var lineOffRate: Double = 0
    var lineOffAmount: Double = 0
    var lineCanKeep: Bool = false
    var payPlanTotal: String = ""
    var payPlanKind: String = ""
    var payPlanKindOptions: [Option] = []
    var payPlanHasParts: Bool = false
    var payPlanParts: [Row] = []
    var payPlanCanAdd: Bool = false
    var payPlanIsEstimate: Bool = false
    var payPlanIsOver: Bool = false
    var payPartTitle: String = ""
    var payPartComesTo: String = ""
    var payPartIsRest: Bool = false
    var payPartIsOwn: Bool = false
    var payPartKind: String = ""
    var payPartPercent: Bool = false
    var payPartFixed: Bool = false
    var payPartRate: Double = 0
    var payPartAmount: Double = 0
    var payPartUnit: String = ""
    var payPartStep: Double = 0
    var payPartDue: String = ""
    var estimatesNone: Bool = false
    var estimatesHas: Bool = false
    var estimatesSummary: String = ""
    var estimatesHasMany: Bool = false
    var estimatesSearch: String = ""
    var estimatesOpen: [Row] = []
    var estimatesOver: [Row] = []
    var estimatesHasOver: Bool = false
    var estimateTitle: String = ""
    var estimateTotal: String = ""
    var estimateStanding: String = ""
    var estimateTone: Tone = .plain
    var estimateUntil: String = ""
    var estimateIsChanged: Bool = false
    var estimateCanEdit: Bool = false
    var estimateCanSend: Bool = false
    var estimateCanSendAgain: Bool = false
    var estimateCanAccept: Bool = false
    var estimateCanAcceptEarly: Bool = false
    var estimateCanDecline: Bool = false
    var estimateCanReopen: Bool = false
    var estimateCanInvoice: Bool = false
    var estimateIsInvoiced: Bool = false
    var estimateInvoice: String = ""
    var estimateCanDelete: Bool = false
    var estimateAskDelete: Bool = false
    var repeatsNone: Bool = false
    var repeatsHas: Bool = false
    var repeatsSummary: String = ""
    var repeatsList: [Row] = []
    var repeatsReady: [Row] = []
    var repeatsHasReady: Bool = false
    var repeatTotal: String = ""
    var repeatStanding: String = ""
    var repeatTone: Tone = .plain
    var repeatEvery: String = ""
    var repeatEveryOptions: [Option] = []
    var repeatNext: String = ""
    var repeatUntil: String = ""
    var repeatIsReady: Bool = false
    var repeatCanMakeEarly: Bool = false
    var repeatIsStopped: Bool = false
    var repeatCanStop: Bool = false
    var repeatMade: [Row] = []
    var repeatHasMade: Bool = false
    var repeatCanDelete: Bool = false
    var repeatAskDelete: Bool = false
    var nudgeTitle: String = ""
    var nudgeSubtitle: String = ""
    var nudgeText: String = ""
    var nudgeLetter: String = ""
    var nudgeWays: [Row] = []
    var paySubtitle: String = ""
    var payUnit: String = ""
    var payStep: Double = 0
    var payTotal: String = ""
    var payTotalDetail: String = ""
    var payIsOpen: Bool = false
    var payIsPart: Bool = false
    var payIsQuick: Bool = false
    var payItem: String = ""
    var payItemOptions: [Option] = []
    var payHasPrice: Bool = false
    var payPrice: Double = 0
    var payClient: String = ""
    var payClientOptions: [Option] = []
    var payHasOpenInvoices: Bool = false
    var payOpenInvoices: [Row] = []
    var payAmount: Double = 0
    var payRest: String = ""
    var payHasTips: Bool = false
    var payTip: String = ""
    var payTipOptions: [Option] = []
    var payHasOwnTip: Bool = false
    var payOwnTip: Double = 0
    var payCanPickWay: Bool = false
    var payHow: String = ""
    var payHowOptions: [Option] = []
    var payHasCash: Bool = false
    var payGiven: String = ""
    var payGivenOptions: [Option] = []
    var payHasOwnGiven: Bool = false
    var payOwnGiven: Double = 0
    var payHasChange: Bool = false
    var payChange: String = ""
    var payHasCode: Bool = false
    var payCodeTitle: String = ""
    var payNeedsVenmo: Bool = false
    var payHasNote: Bool = false
    var payNote: String = ""
    var payCanDone: Bool = false
    var payDoneTitle: String = ""
    var payIsDone: Bool = false
    var payDoneWord: String = ""
    var payDoneText: String = ""
    var paymentTitle: String = ""
    var paymentIsIn: Bool = false
    var paymentIsBack: Bool = false
    var paymentAmount: Double = 0
    var paymentTip: Double = 0
    var paymentFee: Double = 0
    var paymentUnit: String = ""
    var paymentStep: Double = 0
    var paymentHow: String = ""
    var paymentHowOptions: [Option] = []
    var paymentOn: String = ""
    var paymentNote: String = ""
    var paymentCanGiveBack: Bool = false
    var refundAmount: Double = 0
    var refundUnit: String = ""
    var refundStep: Double = 0
    var refundHow: String = ""
    var refundHowOptions: [Option] = []
    var refundNote: String = ""
    var refundMost: String = ""
    var refundCanDone: Bool = false
    var refundDoneTitle: String = ""
    var earningsSummary: String = ""
    var earningsNone: Bool = false
    var earningsHas: Bool = false
    var earningsMonth: String = ""
    var earningsYearTitle: String = ""
    var earningsYear: String = ""
    var earningsOwed: String = ""
    var earningsOwedDetail: String = ""
    var earningsOwedTone: Tone = .plain
    var earningsShow: String = ""
    var earningsHasMany: Bool = false
    var earningsSearch: String = ""
    var earningsList: [Row] = []
    var earningsEmpty: String = ""
    var earningsReady: [Row] = []
    var earningsHasReady: Bool = false
    var earningsCanRemind: Bool = false
    var earningsRemind: Bool = false
    var earningsRefused: Bool = false
    var reportPeriod: String = ""
    var reportPeriodOptions: [Option] = []
    var reportTaken: String = ""
    var reportBefore: String = ""
    var reportSums: [Row] = []
    var reportWays: [Row] = []
    var reportItems: [Row] = []
    var reportInvoiced: String = ""
    var reportHasItems: Bool = false
    var reportCanExport: Bool = false
    var shopName: String = ""
    var shopAddress: String = ""
    var shopAddressRows: [Row] = []
    var shopPhone: String = ""
    var shopEmail: String = ""
    var shopTaxNumber: String = ""
    var shopTax: String = ""
    var shopTaxRate: Double = 0
    var shopHasTax: Bool = false
    var shopTerms: String = ""
    var shopTermsOptions: [Option] = []
    var shopHowToPay: String = ""
    var shopPaying: String = ""
    var shopCanVenmo: Bool = false
    var shopVenmo: String = ""
    var shopVenmoWrong: Bool = false
    var shopHasVenmo: Bool = false
    var shopVenmoBusiness: Bool = false
    var shopTips: String = ""
    var shopTipsOptions: [Option] = []
    var shopCurrency: String = ""
    var shopCurrencyOptions: [Option] = []
    var shopPrices: [Row] = []
    var shopPricesDetail: String = ""
    var shopPriceName: String = ""
    var shopPriceAmount: Double = 0
    var shopPriceUnit: String = ""
    var shopPriceStep: Double = 0
    var shopPriceTaxed: Bool = false
    var shopPriceUsual: Bool = false
    var inspectionSummary: String = ""
    var inspectionFinish: String = ""
    var inspectionCanFinish: Bool = false
    var inspectionHasMeasured: Bool = false
    var inspectionNotMeasured: Bool = false
    var inspectionMeasured: [Row] = []
    var inspectionParts: [Row] = []
    var partTitle: String = ""
    var partSubtitle: String = ""
    var partHow: String = ""
    var partHowOptions: [Option] = []
    var partAgainst: String = ""
    var partHasAgainst: Bool = false
    var partNote: String = ""
    var partPhotos: [Row] = []
    var photoCamera: Bool = false
    var photoTrouble: String = ""
    var photoHasTrouble: Bool = false
    var photoTitle: String = ""
    var photoSubtitle: String = ""
    var photoOne: [Row] = []
    var photoNote: String = ""
    var photoPart: String = ""
    var photoPartOptions: [Option] = []
    var photoAskDelete: Bool = false
    var dueSummary: String = ""
    var dueNone: Bool = false
    var dueHas: Bool = false
    var dueList: [Row] = []
    var dueSoon: [Row] = []
    var dueCanRemind: Bool = false
    var dueRemind: Bool = false
    var dueRefused: Bool = false
    var dueUsual: String = ""
    var dueUsualOptions: [Option] = []
    var dueTitle: String = ""
    var dueSubtitle: String = ""
    var dueText: String = ""
    var dueLetter: String = ""
    var dueWays: [Row] = []
    var dueLaterOptions: [Option] = []
    var dueLater: String = ""
    var activityTitle: String = ""
    var activityList: [Row] = []
    var tuneWord: String = ""
    var tuneWhy: String = ""
    var tuneTone: Tone = .plain
    var tuneStrong: Bool = false
    var tuneProgress: Double = 0
    var tuneLetter: String = ""
    var tuneAccidental: String = ""
    var tuneOctave: String = ""
    var tuneNoteTone: Tone = .plain
    var tuneCents: String = ""
    var tuneCentsTone: Tone = .plain
    var tuneCentsDetail: String = ""
    var tuneFollowing: Bool = false
    var tuneUnison: String = ""
    var tuneUnisonTone: Tone = .plain
    var tuneTarget: String = ""
    var tuneRing: String = ""
    var tuneWave: String = ""
    var tuneWaveDetail: String = ""
    var tuneIsTrace: Bool = false
    var tuneIsBeats: Bool = false
    var tuneLocked: Bool = false
    var tuneLockTitle: String = ""
    var tuneLockIcon: IconName = .info
    var tuneKeysSummary: String = ""
    var tuneGraph: String = ""
    var tuneGraphBig: Bool = false
    var tuneGraphZoomed: String = ""
    var tuneCurveDetail: String = ""
    var tuneKeyDetail: String = ""
    var tuneTimeDetail: String = ""
    var tuneSpectrumDetail: String = ""
    var tunePartialsDetail: String = ""
    var tuneStiffnessDetail: String = ""
    var tuneSoundDetail: String = ""
    var tuneFilteredDetail: String = ""
    var tuneRisesDetail: String = ""
    var tuneDecisionsDetail: String = ""
    var tuneTraceDetail: String = ""
    var tuneBeatsDetail: String = ""
    var tuneHistory: [Row] = []
    var tuneBanner: String = ""
    var tuneBannerButton: String = ""
    var tuneBannerTone: Tone = .plain
    var tuneHasBanner: Bool = false
    var tuneNeedsSweep: Bool = false
    var tuneIsOpen: Bool = false
    var tuneSweepWhy: String = ""
    var tuneSweepButton: String = ""
    var tuneCheckTitle: String = ""
    var tuneHasCheck: Bool = false
    var tuneStep: String = ""
    var tuneHasStep: Bool = false
    var tuneDecisions: [Row] = []
    var sweepPass: String = ""
    var sweepCount: String = ""
    var sweepTime: String = ""
    var sweepPerKey: String = ""
    var sweepKey: String = ""
    var sweepKeyState: String = ""
    var sweepKeyTone: Tone = .plain
    var sweepPartials: String = ""
    var sweepStiffness: String = ""
    var sweepFit: String = ""
    var sweepTries: String = ""
    var sweepMessage: String = ""
    var sweepMessageTone: Tone = .plain
    var sweepStiffnessTitle: String = ""
    var sweepCurveTitle: String = ""
    var sweepCurveState: String = ""
    var sweepCurveTone: Tone = .plain
    var sweepLocked: Bool = false
    var sweepUnlocked: Bool = false
    var sweepCanLock: Bool = false
    var sweepHasWeak: Bool = false
    var checkKey: String = ""
    var checkKeyDetail: String = ""
    var checkIntervals: [Option] = []
    var checkInterval: String = ""
    var checkTitle: String = ""
    var checkExpected: String = ""
    var checkHeard: String = ""
    var checkHeardTone: Tone = .plain
    var checkSure: String = ""
    var checkVerdict: String = ""
    var checkVerdictTone: Tone = .plain
    var checkOffBy: Double = 0
    var checkOffByShown: String = ""
    var checkSaved: [Row] = []
    var octaveName: String = ""
    var octaveWidth: String = ""
    var octaveWidthTone: Tone = .plain
    var octaveWidthDetail: String = ""
    var octaveStage: String = ""
    var octaveStageTone: Tone = .plain
    var octaveVerdict: String = ""
    var octavePairs: [Row] = []
    var octaveGuide: [Row] = []
    var octaveHas: Bool = false
    var octaveNone: Bool = false
    var octaveLog: [Row] = []
    var octaveTestKey: String = ""
    var octaveTestWidth: Double = 0
    var octaveTestWidthShown: String = ""
    var clientTitle: String = ""
    var clientSubtitle: String = ""
    var clientVisit: String = ""
    var clientVisits: [Option] = []
    var clientView: String = ""
    var clientPresenting: Bool = false
    var clientWorking: Bool = false
    var clientAverageTitle: String = ""
    var clientAverage: String = ""
    var clientAverageDetail: String = ""
    var clientWithin: String = ""
    var clientWithinDetail: String = ""
    var clientClean: String = ""
    var clientCleanDetail: String = ""
    var clientHas: Bool = false
    var clientNone: Bool = false
    var clientPlaying: String = ""
    var clientPlayTitle: String = ""
    var clientPlayIcon: IconName = .info
    var clientSelfTitle: String = ""
    var clientSelfProgress: String = ""
    var clientSelfKey: String = ""
    var clientSelfWhere: String = ""
    var clientSelfMessage: String = ""
    var clientSelfTone: Tone = .plain
    var clientSelfRunning: Bool = false
    var clientSelfDone: Bool = false
    var clientSelfResults: [Row] = []
    var clientSelfCanSend: Bool = false
    var methodsCurve: String = ""
    var methodsCurveOptions: [Option] = []
    var methodsCurveText: String = ""
    var methodsKeyboardFit: String = ""
    var methodsKeyboardFitOptions: [Option] = []
    var methodsKeyboardFitText: String = ""
    var methodsStringFit: String = ""
    var methodsStringFitOptions: [Option] = []
    var methodsStringFitText: String = ""
    var methodsShowSweep: Bool = false
    var methodsHasSweep: Bool = false
    var methodsSweepDetail: String = ""
    var methodsCurveName: String = ""
    var methodsChanged: Bool = false
    var planTemperament: String = ""
    var planTemperamentOptions: [Option] = []
    var planTemperamentName: String = ""
    var planTemperamentText: String = ""
    var planTemperamentGraph: String = ""
    var planTemperamentCents: String = ""
    var planRaise: String = ""
    var planRaiseOptions: [Option] = []
    var planRaiseName: String = ""
    var planRaiseText: String = ""
    var planRaiseGraph: String = ""
    var planRaiseOn: Bool = false
    var planCap: String = ""
    var planKind: String = ""
    var planRaiseWarning: String = ""
    var planHasRaiseWarning: Bool = false
    var planOrder: String = ""
    var planOrderOptions: [Option] = []
    var planOrderText: String = ""
    var planChanged: Bool = false
    var stepsTitle: String = ""
    var stepsList: [Row] = []
    var lastHeadline: String = ""
    var lastSummary: String = ""
    var lastHas: Bool = false
    var lastNone: Bool = false
    var lastMethods: [Row] = []
    var settingsA4: Double = 0
    var settingsCurve: String = ""
    var settingsTemperament: String = ""
    var settingsTemperamentOptions: [Option] = []
    var settingsTheme: String = ""
    var settingsLanguage: String = ""
    var settingsLanguageOptions: [Option] = []
    var settingsHasLanguages: Bool = false
    var settingsKeyNames: String = ""
    var settingsKeyNamesOptions: [Option] = []
    var settingsNewDetector: Bool = false
    var settingsNewPianos: String = ""
    var settingsStorage: String = ""
    var settingsVersion: String = ""
    var settingsScreens: String = ""
    var settingsServer: String = ""
    var settingsAccountTitle: String = ""
    var settingsAccountText: String = ""
    var settingsSignedIn: Bool = false
    var settingsSignedOut: Bool = false
    var settingsCanSignIn: Bool = false
    var settingsCanSync: Bool = false
    var settingsFiles: String = ""
    var settingsMobileData: Bool = false
    var settingsAsksMobileData: Bool = false
    var settingsFilesOnly: Bool = false
    var testKey: String = ""
    var testKeyOptions: [Option] = []
    var testStrings: String = ""
    var testOff: Double = 0
    var testOffShown: String = ""
    var testSpread: Double = 0
    var testSpreadShown: String = ""
    var recordingSession: String = ""
    var recordingCondition: String = ""
    var recordingParts: [Row] = []
    var recordingTotal: String = ""
    var recordingRunning: Bool = false
    var recordingIdle: Bool = false
    var recordingBig: String = ""
    var recordingHow: String = ""
    var recordingProgress: String = ""
    var recordingMessage: String = ""
    var recordingMessageTone: Tone = .plain
    var recordingNeedsReady: Bool = false
    var recordingNeedsDone: Bool = false
    var newsUnread: Bool = false
    var newsList: [Row] = []
    var areasList: [Row] = []

    /// The language everything is worded in, which way it runs, and the texts of screens and apps in it.
    private(set) var language = "en"
    /// Whose rules numbers and dates follow, like es-US.
    private(set) var rules = "en"
    private(set) var rightToLeft = false
    private var texts: [String: String] = [:]

    func speak(_ json: Data) throws {
        let c = try JSONDecoder().decode(Texts.self, from: json)
        (language, rules, rightToLeft, texts) = (c.language, c.rules, c.rightToLeft, c.texts)
    }
    subscript(_ named: Named) -> String { texts[named.text] ?? "" }
    subscript(_ wording: Wording) -> String { switch wording { case .named(let n): self[n]; case .state(let key): text(key) } }
    /// One of the app's own, with what goes in the place of `{graph}`.
    func words(_ text: AppText, _ given: [String: String] = [:]) -> String {
        given.reduce(texts[text.rawValue] ?? "") { $0.replacingOccurrences(of: "{\($1.key)}", with: $1.value) }
    }

    /// Takes the core's changes: a JSON object holding only the values that differ.
    func apply(_ json: Data) throws {
        let c = try JSONDecoder().decode(StateChanges.self, from: json)
        if let v = c.appMicOn { appMicOn = v }
        if let v = c.appMicTitle { appMicTitle = v }
        if let v = c.appMicIcon { appMicIcon = v }
        if let v = c.appNotice { appNotice = v }
        if let v = c.appHasNotice { appHasNotice = v }
        if let v = c.appTestPiano { appTestPiano = v }
        if let v = c.todayDate { todayDate = v }
        if let v = c.todayIsWorking { todayIsWorking = v }
        if let v = c.todayVisit { todayVisit = v }
        if let v = c.todayStruck { todayStruck = v }
        if let v = c.todayPianos { todayPianos = v }
        if let v = c.todayDue { todayDue = v }
        if let v = c.todayUnpaid { todayUnpaid = v }
        if let v = c.todayHasUnpaid { todayHasUnpaid = v }
        if let v = c.todayReady { todayReady = v }
        if let v = c.todayHasReady { todayHasReady = v }
        if let v = c.todayLately { todayLately = v }
        if let v = c.todayHasLately { todayHasLately = v }
        if let v = c.pianosList { pianosList = v }
        if let v = c.pianosSearch { pianosSearch = v }
        if let v = c.pianosHasMany { pianosHasMany = v }
        if let v = c.pianoName { pianoName = v }
        if let v = c.pianoVisit { pianoVisit = v }
        if let v = c.pianoList { pianoList = v }
        if let v = c.pianoSearch { pianoSearch = v }
        if let v = c.pianoHasMany { pianoHasMany = v }
        if let v = c.pianoCanGoOn { pianoCanGoOn = v }
        if let v = c.pianoNewName { pianoNewName = v }
        if let v = c.pianoNewPlainLow { pianoNewPlainLow = v }
        if let v = c.pianoNewPlainLowOptions { pianoNewPlainLowOptions = v }
        if let v = c.pianoRename { pianoRename = v }
        if let v = c.pianoA4 { pianoA4 = v }
        if let v = c.pianoStrings { pianoStrings = v }
        if let v = c.pianoPlainLow { pianoPlainLow = v }
        if let v = c.pianoPlainLowOptions { pianoPlainLowOptions = v }
        if let v = c.pianoVisitInfo { pianoVisitInfo = v }
        if let v = c.pianoAskNewVisit { pianoAskNewVisit = v }
        if let v = c.pianoWrongPiano { pianoWrongPiano = v }
        if let v = c.pianoHasWrongPiano { pianoHasWrongPiano = v }
        if let v = c.pianoMoveIntro { pianoMoveIntro = v }
        if let v = c.pianoMoveGroups { pianoMoveGroups = v }
        if let v = c.pianoMoveTo { pianoMoveTo = v }
        if let v = c.pianoMoveToOptions { pianoMoveToOptions = v }
        if let v = c.pianoCanMove { pianoCanMove = v }
        if let v = c.clientsNone { clientsNone = v }
        if let v = c.clientsHas { clientsHas = v }
        if let v = c.clientsSearch { clientsSearch = v }
        if let v = c.clientsList { clientsList = v }
        if let v = c.clientsTitle { clientsTitle = v }
        if let v = c.clientsWays { clientsWays = v }
        if let v = c.clientsNote { clientsNote = v }
        if let v = c.clientsPianos { clientsPianos = v }
        if let v = c.clientsVisits { clientsVisits = v }
        if let v = c.clientsInvoices { clientsInvoices = v }
        if let v = c.clientsEstimates { clientsEstimates = v }
        if let v = c.clientsHasEstimates { clientsHasEstimates = v }
        if let v = c.clientsRepeats { clientsRepeats = v }
        if let v = c.clientsHasRepeats { clientsHasRepeats = v }
        if let v = c.clientsFormTitle { clientsFormTitle = v }
        if let v = c.clientsIsNew { clientsIsNew = v }
        if let v = c.clientsCanAdd { clientsCanAdd = v }
        if let v = c.clientsName { clientsName = v }
        if let v = c.clientsPhone { clientsPhone = v }
        if let v = c.clientsEmail { clientsEmail = v }
        if let v = c.clientsAddress { clientsAddress = v }
        if let v = c.clientsAddressRows { clientsAddressRows = v }
        if let v = c.clientsFormNote { clientsFormNote = v }
        if let v = c.clientsCanDelete { clientsCanDelete = v }
        if let v = c.clientsAskDelete { clientsAskDelete = v }
        if let v = c.pastAsks { pastAsks = v }
        if let v = c.pastText { pastText = v }
        if let v = c.pastProblem { pastProblem = v }
        if let v = c.pastHasProblem { pastHasProblem = v }
        if let v = c.pastHas { pastHas = v }
        if let v = c.pastSummary { pastSummary = v }
        if let v = c.pastMore { pastMore = v }
        if let v = c.pastHasMore { pastHasMore = v }
        if let v = c.pastRows { pastRows = v }
        if let v = c.pastTrouble { pastTrouble = v }
        if let v = c.pastHasTrouble { pastHasTrouble = v }
        if let v = c.pastCanAdd { pastCanAdd = v }
        if let v = c.pastAdd { pastAdd = v }
        if let v = c.pastDone { pastDone = v }
        if let v = c.pastHasDone { pastHasDone = v }
        if let v = c.pastBefore { pastBefore = v }
        if let v = c.pastHasBefore { pastHasBefore = v }
        if let v = c.pastAskUndo { pastAskUndo = v }
        if let v = c.pastUndo { pastUndo = v }
        if let v = c.cardTitle { cardTitle = v }
        if let v = c.cardSubtitle { cardSubtitle = v }
        if let v = c.cardDue { cardDue = v }
        if let v = c.cardStartTitle { cardStartTitle = v }
        if let v = c.cardVisitTitle { cardVisitTitle = v }
        if let v = c.cardCanLook { cardCanLook = v }
        if let v = c.cardClient { cardClient = v }
        if let v = c.cardClientOptions { cardClientOptions = v }
        if let v = c.cardNewClient { cardNewClient = v }
        if let v = c.cardHasClient { cardHasClient = v }
        if let v = c.cardMaker { cardMaker = v }
        if let v = c.cardSerial { cardSerial = v }
        if let v = c.cardYear { cardYear = v }
        if let v = c.cardPlace { cardPlace = v }
        if let v = c.cardEvery { cardEvery = v }
        if let v = c.cardEveryOptions { cardEveryOptions = v }
        if let v = c.cardTunedBefore { cardTunedBefore = v }
        if let v = c.cardNext { cardNext = v }
        if let v = c.cardHasPhotos { cardHasPhotos = v }
        if let v = c.cardPhotos { cardPhotos = v }
        if let v = c.cardVisits { cardVisits = v }
        if let v = c.serviceTitle { serviceTitle = v }
        if let v = c.serviceSubtitle { serviceSubtitle = v }
        if let v = c.serviceSummary { serviceSummary = v }
        if let v = c.serviceStruck { serviceStruck = v }
        if let v = c.serviceTuneTitle { serviceTuneTitle = v }
        if let v = c.serviceCanTune { serviceCanTune = v }
        if let v = c.serviceClient { serviceClient = v }
        if let v = c.serviceHasClient { serviceHasClient = v }
        if let v = c.serviceNote { serviceNote = v }
        if let v = c.serviceTuned { serviceTuned = v }
        if let v = c.servicePhotos { servicePhotos = v }
        if let v = c.serviceInvoiced { serviceInvoiced = v }
        if let v = c.serviceNotInvoiced { serviceNotInvoiced = v }
        if let v = c.serviceEstimates { serviceEstimates = v }
        if let v = c.serviceHasEstimates { serviceHasEstimates = v }
        if let v = c.serviceCanPay { serviceCanPay = v }
        if let v = c.serviceInvoice { serviceInvoice = v }
        if let v = c.invoiceTitle { invoiceTitle = v }
        if let v = c.invoiceSubtitle { invoiceSubtitle = v }
        if let v = c.invoiceClient { invoiceClient = v }
        if let v = c.invoiceClientOptions { invoiceClientOptions = v }
        if let v = c.invoiceNameless { invoiceNameless = v }
        if let v = c.invoiceBig { invoiceBig = v }
        if let v = c.invoiceBigTitle { invoiceBigTitle = v }
        if let v = c.invoiceStanding { invoiceStanding = v }
        if let v = c.invoiceTone { invoiceTone = v }
        if let v = c.invoiceIsChanged { invoiceIsChanged = v }
        if let v = c.invoiceLines { invoiceLines = v }
        if let v = c.invoiceSums { invoiceSums = v }
        if let v = c.invoiceHasSums { invoiceHasSums = v }
        if let v = c.invoicePlan { invoicePlan = v }
        if let v = c.invoiceHasPlan { invoiceHasPlan = v }
        if let v = c.invoiceNoPlan { invoiceNoPlan = v }
        if let v = c.invoicePlanDetail { invoicePlanDetail = v }
        if let v = c.invoiceCanRepeat { invoiceCanRepeat = v }
        if let v = c.invoiceRepeatTitle { invoiceRepeatTitle = v }
        if let v = c.invoiceHasPaid { invoiceHasPaid = v }
        if let v = c.invoicePayments { invoicePayments = v }
        if let v = c.invoiceCanEdit { invoiceCanEdit = v }
        if let v = c.invoiceCanShare { invoiceCanShare = v }
        if let v = c.invoiceShareTitle { invoiceShareTitle = v }
        if let v = c.invoiceCanPay { invoiceCanPay = v }
        if let v = c.invoiceCanRemind { invoiceCanRemind = v }
        if let v = c.invoicePageTitle { invoicePageTitle = v }
        if let v = c.invoiceNumber { invoiceNumber = v }
        if let v = c.invoiceOn { invoiceOn = v }
        if let v = c.invoiceDue { invoiceDue = v }
        if let v = c.invoiceNote { invoiceNote = v }
        if let v = c.invoiceCanDelete { invoiceCanDelete = v }
        if let v = c.invoiceCanCancel { invoiceCanCancel = v }
        if let v = c.invoiceAskDelete { invoiceAskDelete = v }
        if let v = c.invoiceAskCancel { invoiceAskCancel = v }
        if let v = c.invoiceIsCancelled { invoiceIsCancelled = v }
        if let v = c.itemsTitle { itemsTitle = v }
        if let v = c.itemsSearch { itemsSearch = v }
        if let v = c.itemsHasMany { itemsHasMany = v }
        if let v = c.itemsList { itemsList = v }
        if let v = c.itemsCanTakeOff { itemsCanTakeOff = v }
        if let v = c.lineTitle { lineTitle = v }
        if let v = c.lineIsItem { lineIsItem = v }
        if let v = c.lineIsOff { lineIsOff = v }
        if let v = c.lineText { lineText = v }
        if let v = c.lineCount { lineCount = v }
        if let v = c.lineEach { lineEach = v }
        if let v = c.lineAmount { lineAmount = v }
        if let v = c.lineUnit { lineUnit = v }
        if let v = c.lineStep { lineStep = v }
        if let v = c.lineHasTax { lineHasTax = v }
        if let v = c.lineTaxed { lineTaxed = v }
        if let v = c.lineOffKind { lineOffKind = v }
        if let v = c.lineOffPercent { lineOffPercent = v }
        if let v = c.lineOffFixed { lineOffFixed = v }
        if let v = c.lineOffRate { lineOffRate = v }
        if let v = c.lineOffAmount { lineOffAmount = v }
        if let v = c.lineCanKeep { lineCanKeep = v }
        if let v = c.payPlanTotal { payPlanTotal = v }
        if let v = c.payPlanKind { payPlanKind = v }
        if let v = c.payPlanKindOptions { payPlanKindOptions = v }
        if let v = c.payPlanHasParts { payPlanHasParts = v }
        if let v = c.payPlanParts { payPlanParts = v }
        if let v = c.payPlanCanAdd { payPlanCanAdd = v }
        if let v = c.payPlanIsEstimate { payPlanIsEstimate = v }
        if let v = c.payPlanIsOver { payPlanIsOver = v }
        if let v = c.payPartTitle { payPartTitle = v }
        if let v = c.payPartComesTo { payPartComesTo = v }
        if let v = c.payPartIsRest { payPartIsRest = v }
        if let v = c.payPartIsOwn { payPartIsOwn = v }
        if let v = c.payPartKind { payPartKind = v }
        if let v = c.payPartPercent { payPartPercent = v }
        if let v = c.payPartFixed { payPartFixed = v }
        if let v = c.payPartRate { payPartRate = v }
        if let v = c.payPartAmount { payPartAmount = v }
        if let v = c.payPartUnit { payPartUnit = v }
        if let v = c.payPartStep { payPartStep = v }
        if let v = c.payPartDue { payPartDue = v }
        if let v = c.estimatesNone { estimatesNone = v }
        if let v = c.estimatesHas { estimatesHas = v }
        if let v = c.estimatesSummary { estimatesSummary = v }
        if let v = c.estimatesHasMany { estimatesHasMany = v }
        if let v = c.estimatesSearch { estimatesSearch = v }
        if let v = c.estimatesOpen { estimatesOpen = v }
        if let v = c.estimatesOver { estimatesOver = v }
        if let v = c.estimatesHasOver { estimatesHasOver = v }
        if let v = c.estimateTitle { estimateTitle = v }
        if let v = c.estimateTotal { estimateTotal = v }
        if let v = c.estimateStanding { estimateStanding = v }
        if let v = c.estimateTone { estimateTone = v }
        if let v = c.estimateUntil { estimateUntil = v }
        if let v = c.estimateIsChanged { estimateIsChanged = v }
        if let v = c.estimateCanEdit { estimateCanEdit = v }
        if let v = c.estimateCanSend { estimateCanSend = v }
        if let v = c.estimateCanSendAgain { estimateCanSendAgain = v }
        if let v = c.estimateCanAccept { estimateCanAccept = v }
        if let v = c.estimateCanAcceptEarly { estimateCanAcceptEarly = v }
        if let v = c.estimateCanDecline { estimateCanDecline = v }
        if let v = c.estimateCanReopen { estimateCanReopen = v }
        if let v = c.estimateCanInvoice { estimateCanInvoice = v }
        if let v = c.estimateIsInvoiced { estimateIsInvoiced = v }
        if let v = c.estimateInvoice { estimateInvoice = v }
        if let v = c.estimateCanDelete { estimateCanDelete = v }
        if let v = c.estimateAskDelete { estimateAskDelete = v }
        if let v = c.repeatsNone { repeatsNone = v }
        if let v = c.repeatsHas { repeatsHas = v }
        if let v = c.repeatsSummary { repeatsSummary = v }
        if let v = c.repeatsList { repeatsList = v }
        if let v = c.repeatsReady { repeatsReady = v }
        if let v = c.repeatsHasReady { repeatsHasReady = v }
        if let v = c.repeatTotal { repeatTotal = v }
        if let v = c.repeatStanding { repeatStanding = v }
        if let v = c.repeatTone { repeatTone = v }
        if let v = c.repeatEvery { repeatEvery = v }
        if let v = c.repeatEveryOptions { repeatEveryOptions = v }
        if let v = c.repeatNext { repeatNext = v }
        if let v = c.repeatUntil { repeatUntil = v }
        if let v = c.repeatIsReady { repeatIsReady = v }
        if let v = c.repeatCanMakeEarly { repeatCanMakeEarly = v }
        if let v = c.repeatIsStopped { repeatIsStopped = v }
        if let v = c.repeatCanStop { repeatCanStop = v }
        if let v = c.repeatMade { repeatMade = v }
        if let v = c.repeatHasMade { repeatHasMade = v }
        if let v = c.repeatCanDelete { repeatCanDelete = v }
        if let v = c.repeatAskDelete { repeatAskDelete = v }
        if let v = c.nudgeTitle { nudgeTitle = v }
        if let v = c.nudgeSubtitle { nudgeSubtitle = v }
        if let v = c.nudgeText { nudgeText = v }
        if let v = c.nudgeLetter { nudgeLetter = v }
        if let v = c.nudgeWays { nudgeWays = v }
        if let v = c.paySubtitle { paySubtitle = v }
        if let v = c.payUnit { payUnit = v }
        if let v = c.payStep { payStep = v }
        if let v = c.payTotal { payTotal = v }
        if let v = c.payTotalDetail { payTotalDetail = v }
        if let v = c.payIsOpen { payIsOpen = v }
        if let v = c.payIsPart { payIsPart = v }
        if let v = c.payIsQuick { payIsQuick = v }
        if let v = c.payItem { payItem = v }
        if let v = c.payItemOptions { payItemOptions = v }
        if let v = c.payHasPrice { payHasPrice = v }
        if let v = c.payPrice { payPrice = v }
        if let v = c.payClient { payClient = v }
        if let v = c.payClientOptions { payClientOptions = v }
        if let v = c.payHasOpenInvoices { payHasOpenInvoices = v }
        if let v = c.payOpenInvoices { payOpenInvoices = v }
        if let v = c.payAmount { payAmount = v }
        if let v = c.payRest { payRest = v }
        if let v = c.payHasTips { payHasTips = v }
        if let v = c.payTip { payTip = v }
        if let v = c.payTipOptions { payTipOptions = v }
        if let v = c.payHasOwnTip { payHasOwnTip = v }
        if let v = c.payOwnTip { payOwnTip = v }
        if let v = c.payCanPickWay { payCanPickWay = v }
        if let v = c.payHow { payHow = v }
        if let v = c.payHowOptions { payHowOptions = v }
        if let v = c.payHasCash { payHasCash = v }
        if let v = c.payGiven { payGiven = v }
        if let v = c.payGivenOptions { payGivenOptions = v }
        if let v = c.payHasOwnGiven { payHasOwnGiven = v }
        if let v = c.payOwnGiven { payOwnGiven = v }
        if let v = c.payHasChange { payHasChange = v }
        if let v = c.payChange { payChange = v }
        if let v = c.payHasCode { payHasCode = v }
        if let v = c.payCodeTitle { payCodeTitle = v }
        if let v = c.payNeedsVenmo { payNeedsVenmo = v }
        if let v = c.payHasNote { payHasNote = v }
        if let v = c.payNote { payNote = v }
        if let v = c.payCanDone { payCanDone = v }
        if let v = c.payDoneTitle { payDoneTitle = v }
        if let v = c.payIsDone { payIsDone = v }
        if let v = c.payDoneWord { payDoneWord = v }
        if let v = c.payDoneText { payDoneText = v }
        if let v = c.paymentTitle { paymentTitle = v }
        if let v = c.paymentIsIn { paymentIsIn = v }
        if let v = c.paymentIsBack { paymentIsBack = v }
        if let v = c.paymentAmount { paymentAmount = v }
        if let v = c.paymentTip { paymentTip = v }
        if let v = c.paymentFee { paymentFee = v }
        if let v = c.paymentUnit { paymentUnit = v }
        if let v = c.paymentStep { paymentStep = v }
        if let v = c.paymentHow { paymentHow = v }
        if let v = c.paymentHowOptions { paymentHowOptions = v }
        if let v = c.paymentOn { paymentOn = v }
        if let v = c.paymentNote { paymentNote = v }
        if let v = c.paymentCanGiveBack { paymentCanGiveBack = v }
        if let v = c.refundAmount { refundAmount = v }
        if let v = c.refundUnit { refundUnit = v }
        if let v = c.refundStep { refundStep = v }
        if let v = c.refundHow { refundHow = v }
        if let v = c.refundHowOptions { refundHowOptions = v }
        if let v = c.refundNote { refundNote = v }
        if let v = c.refundMost { refundMost = v }
        if let v = c.refundCanDone { refundCanDone = v }
        if let v = c.refundDoneTitle { refundDoneTitle = v }
        if let v = c.earningsSummary { earningsSummary = v }
        if let v = c.earningsNone { earningsNone = v }
        if let v = c.earningsHas { earningsHas = v }
        if let v = c.earningsMonth { earningsMonth = v }
        if let v = c.earningsYearTitle { earningsYearTitle = v }
        if let v = c.earningsYear { earningsYear = v }
        if let v = c.earningsOwed { earningsOwed = v }
        if let v = c.earningsOwedDetail { earningsOwedDetail = v }
        if let v = c.earningsOwedTone { earningsOwedTone = v }
        if let v = c.earningsShow { earningsShow = v }
        if let v = c.earningsHasMany { earningsHasMany = v }
        if let v = c.earningsSearch { earningsSearch = v }
        if let v = c.earningsList { earningsList = v }
        if let v = c.earningsEmpty { earningsEmpty = v }
        if let v = c.earningsReady { earningsReady = v }
        if let v = c.earningsHasReady { earningsHasReady = v }
        if let v = c.earningsCanRemind { earningsCanRemind = v }
        if let v = c.earningsRemind { earningsRemind = v }
        if let v = c.earningsRefused { earningsRefused = v }
        if let v = c.reportPeriod { reportPeriod = v }
        if let v = c.reportPeriodOptions { reportPeriodOptions = v }
        if let v = c.reportTaken { reportTaken = v }
        if let v = c.reportBefore { reportBefore = v }
        if let v = c.reportSums { reportSums = v }
        if let v = c.reportWays { reportWays = v }
        if let v = c.reportItems { reportItems = v }
        if let v = c.reportInvoiced { reportInvoiced = v }
        if let v = c.reportHasItems { reportHasItems = v }
        if let v = c.reportCanExport { reportCanExport = v }
        if let v = c.shopName { shopName = v }
        if let v = c.shopAddress { shopAddress = v }
        if let v = c.shopAddressRows { shopAddressRows = v }
        if let v = c.shopPhone { shopPhone = v }
        if let v = c.shopEmail { shopEmail = v }
        if let v = c.shopTaxNumber { shopTaxNumber = v }
        if let v = c.shopTax { shopTax = v }
        if let v = c.shopTaxRate { shopTaxRate = v }
        if let v = c.shopHasTax { shopHasTax = v }
        if let v = c.shopTerms { shopTerms = v }
        if let v = c.shopTermsOptions { shopTermsOptions = v }
        if let v = c.shopHowToPay { shopHowToPay = v }
        if let v = c.shopPaying { shopPaying = v }
        if let v = c.shopCanVenmo { shopCanVenmo = v }
        if let v = c.shopVenmo { shopVenmo = v }
        if let v = c.shopVenmoWrong { shopVenmoWrong = v }
        if let v = c.shopHasVenmo { shopHasVenmo = v }
        if let v = c.shopVenmoBusiness { shopVenmoBusiness = v }
        if let v = c.shopTips { shopTips = v }
        if let v = c.shopTipsOptions { shopTipsOptions = v }
        if let v = c.shopCurrency { shopCurrency = v }
        if let v = c.shopCurrencyOptions { shopCurrencyOptions = v }
        if let v = c.shopPrices { shopPrices = v }
        if let v = c.shopPricesDetail { shopPricesDetail = v }
        if let v = c.shopPriceName { shopPriceName = v }
        if let v = c.shopPriceAmount { shopPriceAmount = v }
        if let v = c.shopPriceUnit { shopPriceUnit = v }
        if let v = c.shopPriceStep { shopPriceStep = v }
        if let v = c.shopPriceTaxed { shopPriceTaxed = v }
        if let v = c.shopPriceUsual { shopPriceUsual = v }
        if let v = c.inspectionSummary { inspectionSummary = v }
        if let v = c.inspectionFinish { inspectionFinish = v }
        if let v = c.inspectionCanFinish { inspectionCanFinish = v }
        if let v = c.inspectionHasMeasured { inspectionHasMeasured = v }
        if let v = c.inspectionNotMeasured { inspectionNotMeasured = v }
        if let v = c.inspectionMeasured { inspectionMeasured = v }
        if let v = c.inspectionParts { inspectionParts = v }
        if let v = c.partTitle { partTitle = v }
        if let v = c.partSubtitle { partSubtitle = v }
        if let v = c.partHow { partHow = v }
        if let v = c.partHowOptions { partHowOptions = v }
        if let v = c.partAgainst { partAgainst = v }
        if let v = c.partHasAgainst { partHasAgainst = v }
        if let v = c.partNote { partNote = v }
        if let v = c.partPhotos { partPhotos = v }
        if let v = c.photoCamera { photoCamera = v }
        if let v = c.photoTrouble { photoTrouble = v }
        if let v = c.photoHasTrouble { photoHasTrouble = v }
        if let v = c.photoTitle { photoTitle = v }
        if let v = c.photoSubtitle { photoSubtitle = v }
        if let v = c.photoOne { photoOne = v }
        if let v = c.photoNote { photoNote = v }
        if let v = c.photoPart { photoPart = v }
        if let v = c.photoPartOptions { photoPartOptions = v }
        if let v = c.photoAskDelete { photoAskDelete = v }
        if let v = c.dueSummary { dueSummary = v }
        if let v = c.dueNone { dueNone = v }
        if let v = c.dueHas { dueHas = v }
        if let v = c.dueList { dueList = v }
        if let v = c.dueSoon { dueSoon = v }
        if let v = c.dueCanRemind { dueCanRemind = v }
        if let v = c.dueRemind { dueRemind = v }
        if let v = c.dueRefused { dueRefused = v }
        if let v = c.dueUsual { dueUsual = v }
        if let v = c.dueUsualOptions { dueUsualOptions = v }
        if let v = c.dueTitle { dueTitle = v }
        if let v = c.dueSubtitle { dueSubtitle = v }
        if let v = c.dueText { dueText = v }
        if let v = c.dueLetter { dueLetter = v }
        if let v = c.dueWays { dueWays = v }
        if let v = c.dueLaterOptions { dueLaterOptions = v }
        if let v = c.dueLater { dueLater = v }
        if let v = c.activityTitle { activityTitle = v }
        if let v = c.activityList { activityList = v }
        if let v = c.tuneWord { tuneWord = v }
        if let v = c.tuneWhy { tuneWhy = v }
        if let v = c.tuneTone { tuneTone = v }
        if let v = c.tuneStrong { tuneStrong = v }
        if let v = c.tuneProgress { tuneProgress = v }
        if let v = c.tuneLetter { tuneLetter = v }
        if let v = c.tuneAccidental { tuneAccidental = v }
        if let v = c.tuneOctave { tuneOctave = v }
        if let v = c.tuneNoteTone { tuneNoteTone = v }
        if let v = c.tuneCents { tuneCents = v }
        if let v = c.tuneCentsTone { tuneCentsTone = v }
        if let v = c.tuneCentsDetail { tuneCentsDetail = v }
        if let v = c.tuneFollowing { tuneFollowing = v }
        if let v = c.tuneUnison { tuneUnison = v }
        if let v = c.tuneUnisonTone { tuneUnisonTone = v }
        if let v = c.tuneTarget { tuneTarget = v }
        if let v = c.tuneRing { tuneRing = v }
        if let v = c.tuneWave { tuneWave = v }
        if let v = c.tuneWaveDetail { tuneWaveDetail = v }
        if let v = c.tuneIsTrace { tuneIsTrace = v }
        if let v = c.tuneIsBeats { tuneIsBeats = v }
        if let v = c.tuneLocked { tuneLocked = v }
        if let v = c.tuneLockTitle { tuneLockTitle = v }
        if let v = c.tuneLockIcon { tuneLockIcon = v }
        if let v = c.tuneKeysSummary { tuneKeysSummary = v }
        if let v = c.tuneGraph { tuneGraph = v }
        if let v = c.tuneGraphBig { tuneGraphBig = v }
        if let v = c.tuneGraphZoomed { tuneGraphZoomed = v }
        if let v = c.tuneCurveDetail { tuneCurveDetail = v }
        if let v = c.tuneKeyDetail { tuneKeyDetail = v }
        if let v = c.tuneTimeDetail { tuneTimeDetail = v }
        if let v = c.tuneSpectrumDetail { tuneSpectrumDetail = v }
        if let v = c.tunePartialsDetail { tunePartialsDetail = v }
        if let v = c.tuneStiffnessDetail { tuneStiffnessDetail = v }
        if let v = c.tuneSoundDetail { tuneSoundDetail = v }
        if let v = c.tuneFilteredDetail { tuneFilteredDetail = v }
        if let v = c.tuneRisesDetail { tuneRisesDetail = v }
        if let v = c.tuneDecisionsDetail { tuneDecisionsDetail = v }
        if let v = c.tuneTraceDetail { tuneTraceDetail = v }
        if let v = c.tuneBeatsDetail { tuneBeatsDetail = v }
        if let v = c.tuneHistory { tuneHistory = v }
        if let v = c.tuneBanner { tuneBanner = v }
        if let v = c.tuneBannerButton { tuneBannerButton = v }
        if let v = c.tuneBannerTone { tuneBannerTone = v }
        if let v = c.tuneHasBanner { tuneHasBanner = v }
        if let v = c.tuneNeedsSweep { tuneNeedsSweep = v }
        if let v = c.tuneIsOpen { tuneIsOpen = v }
        if let v = c.tuneSweepWhy { tuneSweepWhy = v }
        if let v = c.tuneSweepButton { tuneSweepButton = v }
        if let v = c.tuneCheckTitle { tuneCheckTitle = v }
        if let v = c.tuneHasCheck { tuneHasCheck = v }
        if let v = c.tuneStep { tuneStep = v }
        if let v = c.tuneHasStep { tuneHasStep = v }
        if let v = c.tuneDecisions { tuneDecisions = v }
        if let v = c.sweepPass { sweepPass = v }
        if let v = c.sweepCount { sweepCount = v }
        if let v = c.sweepTime { sweepTime = v }
        if let v = c.sweepPerKey { sweepPerKey = v }
        if let v = c.sweepKey { sweepKey = v }
        if let v = c.sweepKeyState { sweepKeyState = v }
        if let v = c.sweepKeyTone { sweepKeyTone = v }
        if let v = c.sweepPartials { sweepPartials = v }
        if let v = c.sweepStiffness { sweepStiffness = v }
        if let v = c.sweepFit { sweepFit = v }
        if let v = c.sweepTries { sweepTries = v }
        if let v = c.sweepMessage { sweepMessage = v }
        if let v = c.sweepMessageTone { sweepMessageTone = v }
        if let v = c.sweepStiffnessTitle { sweepStiffnessTitle = v }
        if let v = c.sweepCurveTitle { sweepCurveTitle = v }
        if let v = c.sweepCurveState { sweepCurveState = v }
        if let v = c.sweepCurveTone { sweepCurveTone = v }
        if let v = c.sweepLocked { sweepLocked = v }
        if let v = c.sweepUnlocked { sweepUnlocked = v }
        if let v = c.sweepCanLock { sweepCanLock = v }
        if let v = c.sweepHasWeak { sweepHasWeak = v }
        if let v = c.checkKey { checkKey = v }
        if let v = c.checkKeyDetail { checkKeyDetail = v }
        if let v = c.checkIntervals { checkIntervals = v }
        if let v = c.checkInterval { checkInterval = v }
        if let v = c.checkTitle { checkTitle = v }
        if let v = c.checkExpected { checkExpected = v }
        if let v = c.checkHeard { checkHeard = v }
        if let v = c.checkHeardTone { checkHeardTone = v }
        if let v = c.checkSure { checkSure = v }
        if let v = c.checkVerdict { checkVerdict = v }
        if let v = c.checkVerdictTone { checkVerdictTone = v }
        if let v = c.checkOffBy { checkOffBy = v }
        if let v = c.checkOffByShown { checkOffByShown = v }
        if let v = c.checkSaved { checkSaved = v }
        if let v = c.octaveName { octaveName = v }
        if let v = c.octaveWidth { octaveWidth = v }
        if let v = c.octaveWidthTone { octaveWidthTone = v }
        if let v = c.octaveWidthDetail { octaveWidthDetail = v }
        if let v = c.octaveStage { octaveStage = v }
        if let v = c.octaveStageTone { octaveStageTone = v }
        if let v = c.octaveVerdict { octaveVerdict = v }
        if let v = c.octavePairs { octavePairs = v }
        if let v = c.octaveGuide { octaveGuide = v }
        if let v = c.octaveHas { octaveHas = v }
        if let v = c.octaveNone { octaveNone = v }
        if let v = c.octaveLog { octaveLog = v }
        if let v = c.octaveTestKey { octaveTestKey = v }
        if let v = c.octaveTestWidth { octaveTestWidth = v }
        if let v = c.octaveTestWidthShown { octaveTestWidthShown = v }
        if let v = c.clientTitle { clientTitle = v }
        if let v = c.clientSubtitle { clientSubtitle = v }
        if let v = c.clientVisit { clientVisit = v }
        if let v = c.clientVisits { clientVisits = v }
        if let v = c.clientView { clientView = v }
        if let v = c.clientPresenting { clientPresenting = v }
        if let v = c.clientWorking { clientWorking = v }
        if let v = c.clientAverageTitle { clientAverageTitle = v }
        if let v = c.clientAverage { clientAverage = v }
        if let v = c.clientAverageDetail { clientAverageDetail = v }
        if let v = c.clientWithin { clientWithin = v }
        if let v = c.clientWithinDetail { clientWithinDetail = v }
        if let v = c.clientClean { clientClean = v }
        if let v = c.clientCleanDetail { clientCleanDetail = v }
        if let v = c.clientHas { clientHas = v }
        if let v = c.clientNone { clientNone = v }
        if let v = c.clientPlaying { clientPlaying = v }
        if let v = c.clientPlayTitle { clientPlayTitle = v }
        if let v = c.clientPlayIcon { clientPlayIcon = v }
        if let v = c.clientSelfTitle { clientSelfTitle = v }
        if let v = c.clientSelfProgress { clientSelfProgress = v }
        if let v = c.clientSelfKey { clientSelfKey = v }
        if let v = c.clientSelfWhere { clientSelfWhere = v }
        if let v = c.clientSelfMessage { clientSelfMessage = v }
        if let v = c.clientSelfTone { clientSelfTone = v }
        if let v = c.clientSelfRunning { clientSelfRunning = v }
        if let v = c.clientSelfDone { clientSelfDone = v }
        if let v = c.clientSelfResults { clientSelfResults = v }
        if let v = c.clientSelfCanSend { clientSelfCanSend = v }
        if let v = c.methodsCurve { methodsCurve = v }
        if let v = c.methodsCurveOptions { methodsCurveOptions = v }
        if let v = c.methodsCurveText { methodsCurveText = v }
        if let v = c.methodsKeyboardFit { methodsKeyboardFit = v }
        if let v = c.methodsKeyboardFitOptions { methodsKeyboardFitOptions = v }
        if let v = c.methodsKeyboardFitText { methodsKeyboardFitText = v }
        if let v = c.methodsStringFit { methodsStringFit = v }
        if let v = c.methodsStringFitOptions { methodsStringFitOptions = v }
        if let v = c.methodsStringFitText { methodsStringFitText = v }
        if let v = c.methodsShowSweep { methodsShowSweep = v }
        if let v = c.methodsHasSweep { methodsHasSweep = v }
        if let v = c.methodsSweepDetail { methodsSweepDetail = v }
        if let v = c.methodsCurveName { methodsCurveName = v }
        if let v = c.methodsChanged { methodsChanged = v }
        if let v = c.planTemperament { planTemperament = v }
        if let v = c.planTemperamentOptions { planTemperamentOptions = v }
        if let v = c.planTemperamentName { planTemperamentName = v }
        if let v = c.planTemperamentText { planTemperamentText = v }
        if let v = c.planTemperamentGraph { planTemperamentGraph = v }
        if let v = c.planTemperamentCents { planTemperamentCents = v }
        if let v = c.planRaise { planRaise = v }
        if let v = c.planRaiseOptions { planRaiseOptions = v }
        if let v = c.planRaiseName { planRaiseName = v }
        if let v = c.planRaiseText { planRaiseText = v }
        if let v = c.planRaiseGraph { planRaiseGraph = v }
        if let v = c.planRaiseOn { planRaiseOn = v }
        if let v = c.planCap { planCap = v }
        if let v = c.planKind { planKind = v }
        if let v = c.planRaiseWarning { planRaiseWarning = v }
        if let v = c.planHasRaiseWarning { planHasRaiseWarning = v }
        if let v = c.planOrder { planOrder = v }
        if let v = c.planOrderOptions { planOrderOptions = v }
        if let v = c.planOrderText { planOrderText = v }
        if let v = c.planChanged { planChanged = v }
        if let v = c.stepsTitle { stepsTitle = v }
        if let v = c.stepsList { stepsList = v }
        if let v = c.lastHeadline { lastHeadline = v }
        if let v = c.lastSummary { lastSummary = v }
        if let v = c.lastHas { lastHas = v }
        if let v = c.lastNone { lastNone = v }
        if let v = c.lastMethods { lastMethods = v }
        if let v = c.settingsA4 { settingsA4 = v }
        if let v = c.settingsCurve { settingsCurve = v }
        if let v = c.settingsTemperament { settingsTemperament = v }
        if let v = c.settingsTemperamentOptions { settingsTemperamentOptions = v }
        if let v = c.settingsTheme { settingsTheme = v }
        if let v = c.settingsLanguage { settingsLanguage = v }
        if let v = c.settingsLanguageOptions { settingsLanguageOptions = v }
        if let v = c.settingsHasLanguages { settingsHasLanguages = v }
        if let v = c.settingsKeyNames { settingsKeyNames = v }
        if let v = c.settingsKeyNamesOptions { settingsKeyNamesOptions = v }
        if let v = c.settingsNewDetector { settingsNewDetector = v }
        if let v = c.settingsNewPianos { settingsNewPianos = v }
        if let v = c.settingsStorage { settingsStorage = v }
        if let v = c.settingsVersion { settingsVersion = v }
        if let v = c.settingsScreens { settingsScreens = v }
        if let v = c.settingsServer { settingsServer = v }
        if let v = c.settingsAccountTitle { settingsAccountTitle = v }
        if let v = c.settingsAccountText { settingsAccountText = v }
        if let v = c.settingsSignedIn { settingsSignedIn = v }
        if let v = c.settingsSignedOut { settingsSignedOut = v }
        if let v = c.settingsCanSignIn { settingsCanSignIn = v }
        if let v = c.settingsCanSync { settingsCanSync = v }
        if let v = c.settingsFiles { settingsFiles = v }
        if let v = c.settingsMobileData { settingsMobileData = v }
        if let v = c.settingsAsksMobileData { settingsAsksMobileData = v }
        if let v = c.settingsFilesOnly { settingsFilesOnly = v }
        if let v = c.testKey { testKey = v }
        if let v = c.testKeyOptions { testKeyOptions = v }
        if let v = c.testStrings { testStrings = v }
        if let v = c.testOff { testOff = v }
        if let v = c.testOffShown { testOffShown = v }
        if let v = c.testSpread { testSpread = v }
        if let v = c.testSpreadShown { testSpreadShown = v }
        if let v = c.recordingSession { recordingSession = v }
        if let v = c.recordingCondition { recordingCondition = v }
        if let v = c.recordingParts { recordingParts = v }
        if let v = c.recordingTotal { recordingTotal = v }
        if let v = c.recordingRunning { recordingRunning = v }
        if let v = c.recordingIdle { recordingIdle = v }
        if let v = c.recordingBig { recordingBig = v }
        if let v = c.recordingHow { recordingHow = v }
        if let v = c.recordingProgress { recordingProgress = v }
        if let v = c.recordingMessage { recordingMessage = v }
        if let v = c.recordingMessageTone { recordingMessageTone = v }
        if let v = c.recordingNeedsReady { recordingNeedsReady = v }
        if let v = c.recordingNeedsDone { recordingNeedsDone = v }
        if let v = c.newsUnread { newsUnread = v }
        if let v = c.newsList { newsList = v }
        if let v = c.areasList { areasList = v }
    }
    func text(_ key: StateKey) -> String {
        switch key {
        case .appMicTitle: appMicTitle
        case .appNotice: appNotice
        case .todayDate: todayDate
        case .todayVisit: todayVisit
        case .todayStruck: todayStruck
        case .pianosSearch: pianosSearch
        case .pianoName: pianoName
        case .pianoVisit: pianoVisit
        case .pianoSearch: pianoSearch
        case .pianoNewName: pianoNewName
        case .pianoNewPlainLow: pianoNewPlainLow
        case .pianoRename: pianoRename
        case .pianoStrings: pianoStrings
        case .pianoPlainLow: pianoPlainLow
        case .pianoVisitInfo: pianoVisitInfo
        case .pianoWrongPiano: pianoWrongPiano
        case .pianoMoveIntro: pianoMoveIntro
        case .pianoMoveTo: pianoMoveTo
        case .clientsSearch: clientsSearch
        case .clientsTitle: clientsTitle
        case .clientsNote: clientsNote
        case .clientsFormTitle: clientsFormTitle
        case .clientsName: clientsName
        case .clientsPhone: clientsPhone
        case .clientsEmail: clientsEmail
        case .clientsAddress: clientsAddress
        case .clientsFormNote: clientsFormNote
        case .pastText: pastText
        case .pastProblem: pastProblem
        case .pastSummary: pastSummary
        case .pastMore: pastMore
        case .pastAdd: pastAdd
        case .pastDone: pastDone
        case .pastUndo: pastUndo
        case .cardTitle: cardTitle
        case .cardSubtitle: cardSubtitle
        case .cardDue: cardDue
        case .cardStartTitle: cardStartTitle
        case .cardVisitTitle: cardVisitTitle
        case .cardClient: cardClient
        case .cardNewClient: cardNewClient
        case .cardMaker: cardMaker
        case .cardSerial: cardSerial
        case .cardYear: cardYear
        case .cardPlace: cardPlace
        case .cardEvery: cardEvery
        case .cardTunedBefore: cardTunedBefore
        case .cardNext: cardNext
        case .serviceTitle: serviceTitle
        case .serviceSubtitle: serviceSubtitle
        case .serviceSummary: serviceSummary
        case .serviceStruck: serviceStruck
        case .serviceTuneTitle: serviceTuneTitle
        case .serviceClient: serviceClient
        case .serviceNote: serviceNote
        case .invoiceTitle: invoiceTitle
        case .invoiceSubtitle: invoiceSubtitle
        case .invoiceClient: invoiceClient
        case .invoiceBig: invoiceBig
        case .invoiceBigTitle: invoiceBigTitle
        case .invoiceStanding: invoiceStanding
        case .invoicePlanDetail: invoicePlanDetail
        case .invoiceRepeatTitle: invoiceRepeatTitle
        case .invoiceShareTitle: invoiceShareTitle
        case .invoicePageTitle: invoicePageTitle
        case .invoiceNumber: invoiceNumber
        case .invoiceOn: invoiceOn
        case .invoiceDue: invoiceDue
        case .invoiceNote: invoiceNote
        case .itemsTitle: itemsTitle
        case .itemsSearch: itemsSearch
        case .lineTitle: lineTitle
        case .lineText: lineText
        case .lineAmount: lineAmount
        case .lineUnit: lineUnit
        case .lineOffKind: lineOffKind
        case .payPlanTotal: payPlanTotal
        case .payPlanKind: payPlanKind
        case .payPartTitle: payPartTitle
        case .payPartComesTo: payPartComesTo
        case .payPartKind: payPartKind
        case .payPartUnit: payPartUnit
        case .payPartDue: payPartDue
        case .estimatesSummary: estimatesSummary
        case .estimatesSearch: estimatesSearch
        case .estimateTitle: estimateTitle
        case .estimateTotal: estimateTotal
        case .estimateStanding: estimateStanding
        case .estimateUntil: estimateUntil
        case .estimateInvoice: estimateInvoice
        case .repeatsSummary: repeatsSummary
        case .repeatTotal: repeatTotal
        case .repeatStanding: repeatStanding
        case .repeatEvery: repeatEvery
        case .repeatNext: repeatNext
        case .repeatUntil: repeatUntil
        case .nudgeTitle: nudgeTitle
        case .nudgeSubtitle: nudgeSubtitle
        case .nudgeText: nudgeText
        case .nudgeLetter: nudgeLetter
        case .paySubtitle: paySubtitle
        case .payUnit: payUnit
        case .payTotal: payTotal
        case .payTotalDetail: payTotalDetail
        case .payItem: payItem
        case .payClient: payClient
        case .payRest: payRest
        case .payTip: payTip
        case .payHow: payHow
        case .payGiven: payGiven
        case .payChange: payChange
        case .payCodeTitle: payCodeTitle
        case .payNote: payNote
        case .payDoneTitle: payDoneTitle
        case .payDoneWord: payDoneWord
        case .payDoneText: payDoneText
        case .paymentTitle: paymentTitle
        case .paymentUnit: paymentUnit
        case .paymentHow: paymentHow
        case .paymentOn: paymentOn
        case .paymentNote: paymentNote
        case .refundUnit: refundUnit
        case .refundHow: refundHow
        case .refundNote: refundNote
        case .refundMost: refundMost
        case .refundDoneTitle: refundDoneTitle
        case .earningsSummary: earningsSummary
        case .earningsMonth: earningsMonth
        case .earningsYearTitle: earningsYearTitle
        case .earningsYear: earningsYear
        case .earningsOwed: earningsOwed
        case .earningsOwedDetail: earningsOwedDetail
        case .earningsShow: earningsShow
        case .earningsSearch: earningsSearch
        case .earningsEmpty: earningsEmpty
        case .reportPeriod: reportPeriod
        case .reportTaken: reportTaken
        case .reportBefore: reportBefore
        case .reportInvoiced: reportInvoiced
        case .shopName: shopName
        case .shopAddress: shopAddress
        case .shopPhone: shopPhone
        case .shopEmail: shopEmail
        case .shopTaxNumber: shopTaxNumber
        case .shopTax: shopTax
        case .shopTerms: shopTerms
        case .shopHowToPay: shopHowToPay
        case .shopPaying: shopPaying
        case .shopVenmo: shopVenmo
        case .shopTips: shopTips
        case .shopCurrency: shopCurrency
        case .shopPricesDetail: shopPricesDetail
        case .shopPriceName: shopPriceName
        case .shopPriceUnit: shopPriceUnit
        case .inspectionSummary: inspectionSummary
        case .inspectionFinish: inspectionFinish
        case .partTitle: partTitle
        case .partSubtitle: partSubtitle
        case .partHow: partHow
        case .partAgainst: partAgainst
        case .partNote: partNote
        case .photoTrouble: photoTrouble
        case .photoTitle: photoTitle
        case .photoSubtitle: photoSubtitle
        case .photoNote: photoNote
        case .photoPart: photoPart
        case .dueSummary: dueSummary
        case .dueUsual: dueUsual
        case .dueTitle: dueTitle
        case .dueSubtitle: dueSubtitle
        case .dueText: dueText
        case .dueLetter: dueLetter
        case .dueLater: dueLater
        case .activityTitle: activityTitle
        case .tuneWord: tuneWord
        case .tuneWhy: tuneWhy
        case .tuneLetter: tuneLetter
        case .tuneAccidental: tuneAccidental
        case .tuneOctave: tuneOctave
        case .tuneCents: tuneCents
        case .tuneCentsDetail: tuneCentsDetail
        case .tuneUnison: tuneUnison
        case .tuneTarget: tuneTarget
        case .tuneRing: tuneRing
        case .tuneWave: tuneWave
        case .tuneWaveDetail: tuneWaveDetail
        case .tuneLockTitle: tuneLockTitle
        case .tuneKeysSummary: tuneKeysSummary
        case .tuneGraph: tuneGraph
        case .tuneGraphZoomed: tuneGraphZoomed
        case .tuneCurveDetail: tuneCurveDetail
        case .tuneKeyDetail: tuneKeyDetail
        case .tuneTimeDetail: tuneTimeDetail
        case .tuneSpectrumDetail: tuneSpectrumDetail
        case .tunePartialsDetail: tunePartialsDetail
        case .tuneStiffnessDetail: tuneStiffnessDetail
        case .tuneSoundDetail: tuneSoundDetail
        case .tuneFilteredDetail: tuneFilteredDetail
        case .tuneRisesDetail: tuneRisesDetail
        case .tuneDecisionsDetail: tuneDecisionsDetail
        case .tuneTraceDetail: tuneTraceDetail
        case .tuneBeatsDetail: tuneBeatsDetail
        case .tuneBanner: tuneBanner
        case .tuneBannerButton: tuneBannerButton
        case .tuneSweepWhy: tuneSweepWhy
        case .tuneSweepButton: tuneSweepButton
        case .tuneCheckTitle: tuneCheckTitle
        case .tuneStep: tuneStep
        case .sweepPass: sweepPass
        case .sweepCount: sweepCount
        case .sweepTime: sweepTime
        case .sweepPerKey: sweepPerKey
        case .sweepKey: sweepKey
        case .sweepKeyState: sweepKeyState
        case .sweepPartials: sweepPartials
        case .sweepStiffness: sweepStiffness
        case .sweepFit: sweepFit
        case .sweepTries: sweepTries
        case .sweepMessage: sweepMessage
        case .sweepStiffnessTitle: sweepStiffnessTitle
        case .sweepCurveTitle: sweepCurveTitle
        case .sweepCurveState: sweepCurveState
        case .checkKey: checkKey
        case .checkKeyDetail: checkKeyDetail
        case .checkInterval: checkInterval
        case .checkTitle: checkTitle
        case .checkExpected: checkExpected
        case .checkHeard: checkHeard
        case .checkSure: checkSure
        case .checkVerdict: checkVerdict
        case .checkOffByShown: checkOffByShown
        case .octaveName: octaveName
        case .octaveWidth: octaveWidth
        case .octaveWidthDetail: octaveWidthDetail
        case .octaveStage: octaveStage
        case .octaveVerdict: octaveVerdict
        case .octaveTestKey: octaveTestKey
        case .octaveTestWidthShown: octaveTestWidthShown
        case .clientTitle: clientTitle
        case .clientSubtitle: clientSubtitle
        case .clientVisit: clientVisit
        case .clientView: clientView
        case .clientAverageTitle: clientAverageTitle
        case .clientAverage: clientAverage
        case .clientAverageDetail: clientAverageDetail
        case .clientWithin: clientWithin
        case .clientWithinDetail: clientWithinDetail
        case .clientClean: clientClean
        case .clientCleanDetail: clientCleanDetail
        case .clientPlaying: clientPlaying
        case .clientPlayTitle: clientPlayTitle
        case .clientSelfTitle: clientSelfTitle
        case .clientSelfProgress: clientSelfProgress
        case .clientSelfKey: clientSelfKey
        case .clientSelfWhere: clientSelfWhere
        case .clientSelfMessage: clientSelfMessage
        case .methodsCurve: methodsCurve
        case .methodsCurveText: methodsCurveText
        case .methodsKeyboardFit: methodsKeyboardFit
        case .methodsKeyboardFitText: methodsKeyboardFitText
        case .methodsStringFit: methodsStringFit
        case .methodsStringFitText: methodsStringFitText
        case .methodsSweepDetail: methodsSweepDetail
        case .methodsCurveName: methodsCurveName
        case .planTemperament: planTemperament
        case .planTemperamentName: planTemperamentName
        case .planTemperamentText: planTemperamentText
        case .planTemperamentGraph: planTemperamentGraph
        case .planTemperamentCents: planTemperamentCents
        case .planRaise: planRaise
        case .planRaiseName: planRaiseName
        case .planRaiseText: planRaiseText
        case .planRaiseGraph: planRaiseGraph
        case .planCap: planCap
        case .planKind: planKind
        case .planRaiseWarning: planRaiseWarning
        case .planOrder: planOrder
        case .planOrderText: planOrderText
        case .stepsTitle: stepsTitle
        case .lastHeadline: lastHeadline
        case .lastSummary: lastSummary
        case .settingsCurve: settingsCurve
        case .settingsTemperament: settingsTemperament
        case .settingsTheme: settingsTheme
        case .settingsLanguage: settingsLanguage
        case .settingsKeyNames: settingsKeyNames
        case .settingsNewPianos: settingsNewPianos
        case .settingsStorage: settingsStorage
        case .settingsVersion: settingsVersion
        case .settingsScreens: settingsScreens
        case .settingsServer: settingsServer
        case .settingsAccountTitle: settingsAccountTitle
        case .settingsAccountText: settingsAccountText
        case .settingsFiles: settingsFiles
        case .testKey: testKey
        case .testStrings: testStrings
        case .testOffShown: testOffShown
        case .testSpreadShown: testSpreadShown
        case .recordingSession: recordingSession
        case .recordingCondition: recordingCondition
        case .recordingTotal: recordingTotal
        case .recordingBig: recordingBig
        case .recordingHow: recordingHow
        case .recordingProgress: recordingProgress
        case .recordingMessage: recordingMessage
        default: preconditionFailure("\(key.rawValue) isn't text")
        }
    }
    func bool(_ key: StateKey) -> Bool {
        switch key {
        case .appMicOn: appMicOn
        case .appHasNotice: appHasNotice
        case .appTestPiano: appTestPiano
        case .todayIsWorking: todayIsWorking
        case .todayHasUnpaid: todayHasUnpaid
        case .todayHasReady: todayHasReady
        case .todayHasLately: todayHasLately
        case .pianosHasMany: pianosHasMany
        case .pianoHasMany: pianoHasMany
        case .pianoCanGoOn: pianoCanGoOn
        case .pianoAskNewVisit: pianoAskNewVisit
        case .pianoHasWrongPiano: pianoHasWrongPiano
        case .pianoCanMove: pianoCanMove
        case .clientsNone: clientsNone
        case .clientsHas: clientsHas
        case .clientsHasEstimates: clientsHasEstimates
        case .clientsHasRepeats: clientsHasRepeats
        case .clientsIsNew: clientsIsNew
        case .clientsCanAdd: clientsCanAdd
        case .clientsCanDelete: clientsCanDelete
        case .clientsAskDelete: clientsAskDelete
        case .pastAsks: pastAsks
        case .pastHasProblem: pastHasProblem
        case .pastHas: pastHas
        case .pastHasMore: pastHasMore
        case .pastHasTrouble: pastHasTrouble
        case .pastCanAdd: pastCanAdd
        case .pastHasDone: pastHasDone
        case .pastHasBefore: pastHasBefore
        case .pastAskUndo: pastAskUndo
        case .cardCanLook: cardCanLook
        case .cardHasClient: cardHasClient
        case .cardHasPhotos: cardHasPhotos
        case .serviceCanTune: serviceCanTune
        case .serviceHasClient: serviceHasClient
        case .serviceTuned: serviceTuned
        case .serviceInvoiced: serviceInvoiced
        case .serviceNotInvoiced: serviceNotInvoiced
        case .serviceHasEstimates: serviceHasEstimates
        case .serviceCanPay: serviceCanPay
        case .invoiceNameless: invoiceNameless
        case .invoiceIsChanged: invoiceIsChanged
        case .invoiceHasSums: invoiceHasSums
        case .invoiceHasPlan: invoiceHasPlan
        case .invoiceNoPlan: invoiceNoPlan
        case .invoiceCanRepeat: invoiceCanRepeat
        case .invoiceHasPaid: invoiceHasPaid
        case .invoiceCanEdit: invoiceCanEdit
        case .invoiceCanShare: invoiceCanShare
        case .invoiceCanPay: invoiceCanPay
        case .invoiceCanRemind: invoiceCanRemind
        case .invoiceCanDelete: invoiceCanDelete
        case .invoiceCanCancel: invoiceCanCancel
        case .invoiceAskDelete: invoiceAskDelete
        case .invoiceAskCancel: invoiceAskCancel
        case .invoiceIsCancelled: invoiceIsCancelled
        case .itemsHasMany: itemsHasMany
        case .itemsCanTakeOff: itemsCanTakeOff
        case .lineIsItem: lineIsItem
        case .lineIsOff: lineIsOff
        case .lineHasTax: lineHasTax
        case .lineTaxed: lineTaxed
        case .lineOffPercent: lineOffPercent
        case .lineOffFixed: lineOffFixed
        case .lineCanKeep: lineCanKeep
        case .payPlanHasParts: payPlanHasParts
        case .payPlanCanAdd: payPlanCanAdd
        case .payPlanIsEstimate: payPlanIsEstimate
        case .payPlanIsOver: payPlanIsOver
        case .payPartIsRest: payPartIsRest
        case .payPartIsOwn: payPartIsOwn
        case .payPartPercent: payPartPercent
        case .payPartFixed: payPartFixed
        case .estimatesNone: estimatesNone
        case .estimatesHas: estimatesHas
        case .estimatesHasMany: estimatesHasMany
        case .estimatesHasOver: estimatesHasOver
        case .estimateIsChanged: estimateIsChanged
        case .estimateCanEdit: estimateCanEdit
        case .estimateCanSend: estimateCanSend
        case .estimateCanSendAgain: estimateCanSendAgain
        case .estimateCanAccept: estimateCanAccept
        case .estimateCanAcceptEarly: estimateCanAcceptEarly
        case .estimateCanDecline: estimateCanDecline
        case .estimateCanReopen: estimateCanReopen
        case .estimateCanInvoice: estimateCanInvoice
        case .estimateIsInvoiced: estimateIsInvoiced
        case .estimateCanDelete: estimateCanDelete
        case .estimateAskDelete: estimateAskDelete
        case .repeatsNone: repeatsNone
        case .repeatsHas: repeatsHas
        case .repeatsHasReady: repeatsHasReady
        case .repeatIsReady: repeatIsReady
        case .repeatCanMakeEarly: repeatCanMakeEarly
        case .repeatIsStopped: repeatIsStopped
        case .repeatCanStop: repeatCanStop
        case .repeatHasMade: repeatHasMade
        case .repeatCanDelete: repeatCanDelete
        case .repeatAskDelete: repeatAskDelete
        case .payIsOpen: payIsOpen
        case .payIsPart: payIsPart
        case .payIsQuick: payIsQuick
        case .payHasPrice: payHasPrice
        case .payHasOpenInvoices: payHasOpenInvoices
        case .payHasTips: payHasTips
        case .payHasOwnTip: payHasOwnTip
        case .payCanPickWay: payCanPickWay
        case .payHasCash: payHasCash
        case .payHasOwnGiven: payHasOwnGiven
        case .payHasChange: payHasChange
        case .payHasCode: payHasCode
        case .payNeedsVenmo: payNeedsVenmo
        case .payHasNote: payHasNote
        case .payCanDone: payCanDone
        case .payIsDone: payIsDone
        case .paymentIsIn: paymentIsIn
        case .paymentIsBack: paymentIsBack
        case .paymentCanGiveBack: paymentCanGiveBack
        case .refundCanDone: refundCanDone
        case .earningsNone: earningsNone
        case .earningsHas: earningsHas
        case .earningsHasMany: earningsHasMany
        case .earningsHasReady: earningsHasReady
        case .earningsCanRemind: earningsCanRemind
        case .earningsRemind: earningsRemind
        case .earningsRefused: earningsRefused
        case .reportHasItems: reportHasItems
        case .reportCanExport: reportCanExport
        case .shopHasTax: shopHasTax
        case .shopCanVenmo: shopCanVenmo
        case .shopVenmoWrong: shopVenmoWrong
        case .shopHasVenmo: shopHasVenmo
        case .shopVenmoBusiness: shopVenmoBusiness
        case .shopPriceTaxed: shopPriceTaxed
        case .shopPriceUsual: shopPriceUsual
        case .inspectionCanFinish: inspectionCanFinish
        case .inspectionHasMeasured: inspectionHasMeasured
        case .inspectionNotMeasured: inspectionNotMeasured
        case .partHasAgainst: partHasAgainst
        case .photoCamera: photoCamera
        case .photoHasTrouble: photoHasTrouble
        case .photoAskDelete: photoAskDelete
        case .dueNone: dueNone
        case .dueHas: dueHas
        case .dueCanRemind: dueCanRemind
        case .dueRemind: dueRemind
        case .dueRefused: dueRefused
        case .tuneStrong: tuneStrong
        case .tuneFollowing: tuneFollowing
        case .tuneIsTrace: tuneIsTrace
        case .tuneIsBeats: tuneIsBeats
        case .tuneLocked: tuneLocked
        case .tuneGraphBig: tuneGraphBig
        case .tuneHasBanner: tuneHasBanner
        case .tuneNeedsSweep: tuneNeedsSweep
        case .tuneIsOpen: tuneIsOpen
        case .tuneHasCheck: tuneHasCheck
        case .tuneHasStep: tuneHasStep
        case .sweepLocked: sweepLocked
        case .sweepUnlocked: sweepUnlocked
        case .sweepCanLock: sweepCanLock
        case .sweepHasWeak: sweepHasWeak
        case .octaveHas: octaveHas
        case .octaveNone: octaveNone
        case .clientPresenting: clientPresenting
        case .clientWorking: clientWorking
        case .clientHas: clientHas
        case .clientNone: clientNone
        case .clientSelfRunning: clientSelfRunning
        case .clientSelfDone: clientSelfDone
        case .clientSelfCanSend: clientSelfCanSend
        case .methodsShowSweep: methodsShowSweep
        case .methodsHasSweep: methodsHasSweep
        case .methodsChanged: methodsChanged
        case .planRaiseOn: planRaiseOn
        case .planHasRaiseWarning: planHasRaiseWarning
        case .planChanged: planChanged
        case .lastHas: lastHas
        case .lastNone: lastNone
        case .settingsHasLanguages: settingsHasLanguages
        case .settingsNewDetector: settingsNewDetector
        case .settingsSignedIn: settingsSignedIn
        case .settingsSignedOut: settingsSignedOut
        case .settingsCanSignIn: settingsCanSignIn
        case .settingsCanSync: settingsCanSync
        case .settingsMobileData: settingsMobileData
        case .settingsAsksMobileData: settingsAsksMobileData
        case .settingsFilesOnly: settingsFilesOnly
        case .recordingRunning: recordingRunning
        case .recordingIdle: recordingIdle
        case .recordingNeedsReady: recordingNeedsReady
        case .recordingNeedsDone: recordingNeedsDone
        case .newsUnread: newsUnread
        default: preconditionFailure("\(key.rawValue) isn't bool")
        }
    }
    func number(_ key: StateKey) -> Double {
        switch key {
        case .pianoA4: pianoA4
        case .lineCount: lineCount
        case .lineEach: lineEach
        case .lineStep: lineStep
        case .lineOffRate: lineOffRate
        case .lineOffAmount: lineOffAmount
        case .payPartRate: payPartRate
        case .payPartAmount: payPartAmount
        case .payPartStep: payPartStep
        case .payStep: payStep
        case .payPrice: payPrice
        case .payAmount: payAmount
        case .payOwnTip: payOwnTip
        case .payOwnGiven: payOwnGiven
        case .paymentAmount: paymentAmount
        case .paymentTip: paymentTip
        case .paymentFee: paymentFee
        case .paymentStep: paymentStep
        case .refundAmount: refundAmount
        case .refundStep: refundStep
        case .shopTaxRate: shopTaxRate
        case .shopPriceAmount: shopPriceAmount
        case .shopPriceStep: shopPriceStep
        case .tuneProgress: tuneProgress
        case .checkOffBy: checkOffBy
        case .octaveTestWidth: octaveTestWidth
        case .settingsA4: settingsA4
        case .testOff: testOff
        case .testSpread: testSpread
        default: preconditionFailure("\(key.rawValue) isn't number")
        }
    }
    func tone(_ key: StateKey) -> Tone {
        switch key {
        case .invoiceTone: invoiceTone
        case .estimateTone: estimateTone
        case .repeatTone: repeatTone
        case .earningsOwedTone: earningsOwedTone
        case .tuneTone: tuneTone
        case .tuneNoteTone: tuneNoteTone
        case .tuneCentsTone: tuneCentsTone
        case .tuneUnisonTone: tuneUnisonTone
        case .tuneBannerTone: tuneBannerTone
        case .sweepKeyTone: sweepKeyTone
        case .sweepMessageTone: sweepMessageTone
        case .sweepCurveTone: sweepCurveTone
        case .checkHeardTone: checkHeardTone
        case .checkVerdictTone: checkVerdictTone
        case .octaveWidthTone: octaveWidthTone
        case .octaveStageTone: octaveStageTone
        case .clientSelfTone: clientSelfTone
        case .recordingMessageTone: recordingMessageTone
        default: preconditionFailure("\(key.rawValue) isn't tone")
        }
    }
    func icon(_ key: StateKey) -> IconName {
        switch key {
        case .appMicIcon: appMicIcon
        case .tuneLockIcon: tuneLockIcon
        case .clientPlayIcon: clientPlayIcon
        default: preconditionFailure("\(key.rawValue) isn't icon")
        }
    }
    func rows(_ key: StateKey) -> [Row] {
        switch key {
        case .todayPianos: todayPianos
        case .todayDue: todayDue
        case .todayUnpaid: todayUnpaid
        case .todayReady: todayReady
        case .todayLately: todayLately
        case .pianosList: pianosList
        case .pianoList: pianoList
        case .pianoMoveGroups: pianoMoveGroups
        case .clientsList: clientsList
        case .clientsWays: clientsWays
        case .clientsPianos: clientsPianos
        case .clientsVisits: clientsVisits
        case .clientsInvoices: clientsInvoices
        case .clientsEstimates: clientsEstimates
        case .clientsRepeats: clientsRepeats
        case .clientsAddressRows: clientsAddressRows
        case .pastRows: pastRows
        case .pastTrouble: pastTrouble
        case .pastBefore: pastBefore
        case .cardPhotos: cardPhotos
        case .cardVisits: cardVisits
        case .servicePhotos: servicePhotos
        case .serviceEstimates: serviceEstimates
        case .serviceInvoice: serviceInvoice
        case .invoiceLines: invoiceLines
        case .invoiceSums: invoiceSums
        case .invoicePlan: invoicePlan
        case .invoicePayments: invoicePayments
        case .itemsList: itemsList
        case .payPlanParts: payPlanParts
        case .estimatesOpen: estimatesOpen
        case .estimatesOver: estimatesOver
        case .repeatsList: repeatsList
        case .repeatsReady: repeatsReady
        case .repeatMade: repeatMade
        case .nudgeWays: nudgeWays
        case .payOpenInvoices: payOpenInvoices
        case .earningsList: earningsList
        case .earningsReady: earningsReady
        case .reportSums: reportSums
        case .reportWays: reportWays
        case .reportItems: reportItems
        case .shopAddressRows: shopAddressRows
        case .shopPrices: shopPrices
        case .inspectionMeasured: inspectionMeasured
        case .inspectionParts: inspectionParts
        case .partPhotos: partPhotos
        case .photoOne: photoOne
        case .dueList: dueList
        case .dueSoon: dueSoon
        case .dueWays: dueWays
        case .activityList: activityList
        case .tuneHistory: tuneHistory
        case .tuneDecisions: tuneDecisions
        case .checkSaved: checkSaved
        case .octavePairs: octavePairs
        case .octaveGuide: octaveGuide
        case .octaveLog: octaveLog
        case .clientSelfResults: clientSelfResults
        case .stepsList: stepsList
        case .lastMethods: lastMethods
        case .recordingParts: recordingParts
        case .newsList: newsList
        case .areasList: areasList
        default: preconditionFailure("\(key.rawValue) isn't rows")
        }
    }
    func options(_ key: StateKey) -> [Option] {
        switch key {
        case .pianoNewPlainLowOptions: pianoNewPlainLowOptions
        case .pianoPlainLowOptions: pianoPlainLowOptions
        case .pianoMoveToOptions: pianoMoveToOptions
        case .cardClientOptions: cardClientOptions
        case .cardEveryOptions: cardEveryOptions
        case .invoiceClientOptions: invoiceClientOptions
        case .payPlanKindOptions: payPlanKindOptions
        case .repeatEveryOptions: repeatEveryOptions
        case .payItemOptions: payItemOptions
        case .payClientOptions: payClientOptions
        case .payTipOptions: payTipOptions
        case .payHowOptions: payHowOptions
        case .payGivenOptions: payGivenOptions
        case .paymentHowOptions: paymentHowOptions
        case .refundHowOptions: refundHowOptions
        case .reportPeriodOptions: reportPeriodOptions
        case .shopTermsOptions: shopTermsOptions
        case .shopTipsOptions: shopTipsOptions
        case .shopCurrencyOptions: shopCurrencyOptions
        case .partHowOptions: partHowOptions
        case .photoPartOptions: photoPartOptions
        case .dueUsualOptions: dueUsualOptions
        case .dueLaterOptions: dueLaterOptions
        case .checkIntervals: checkIntervals
        case .clientVisits: clientVisits
        case .methodsCurveOptions: methodsCurveOptions
        case .methodsKeyboardFitOptions: methodsKeyboardFitOptions
        case .methodsStringFitOptions: methodsStringFitOptions
        case .planTemperamentOptions: planTemperamentOptions
        case .planRaiseOptions: planRaiseOptions
        case .planOrderOptions: planOrderOptions
        case .settingsTemperamentOptions: settingsTemperamentOptions
        case .settingsLanguageOptions: settingsLanguageOptions
        case .settingsKeyNamesOptions: settingsKeyNamesOptions
        case .testKeyOptions: testKeyOptions
        default: preconditionFailure("\(key.rawValue) isn't options")
        }
    }
}
private struct Texts: Decodable { let language: String; let rules: String; let rightToLeft: Bool; let texts: [String: String] }
private struct StateChanges: Decodable {
    let appMicOn: Bool?
    let appMicTitle: String?
    let appMicIcon: IconName?
    let appNotice: String?
    let appHasNotice: Bool?
    let appTestPiano: Bool?
    let todayDate: String?
    let todayIsWorking: Bool?
    let todayVisit: String?
    let todayStruck: String?
    let todayPianos: [Row]?
    let todayDue: [Row]?
    let todayUnpaid: [Row]?
    let todayHasUnpaid: Bool?
    let todayReady: [Row]?
    let todayHasReady: Bool?
    let todayLately: [Row]?
    let todayHasLately: Bool?
    let pianosList: [Row]?
    let pianosSearch: String?
    let pianosHasMany: Bool?
    let pianoName: String?
    let pianoVisit: String?
    let pianoList: [Row]?
    let pianoSearch: String?
    let pianoHasMany: Bool?
    let pianoCanGoOn: Bool?
    let pianoNewName: String?
    let pianoNewPlainLow: String?
    let pianoNewPlainLowOptions: [Option]?
    let pianoRename: String?
    let pianoA4: Double?
    let pianoStrings: String?
    let pianoPlainLow: String?
    let pianoPlainLowOptions: [Option]?
    let pianoVisitInfo: String?
    let pianoAskNewVisit: Bool?
    let pianoWrongPiano: String?
    let pianoHasWrongPiano: Bool?
    let pianoMoveIntro: String?
    let pianoMoveGroups: [Row]?
    let pianoMoveTo: String?
    let pianoMoveToOptions: [Option]?
    let pianoCanMove: Bool?
    let clientsNone: Bool?
    let clientsHas: Bool?
    let clientsSearch: String?
    let clientsList: [Row]?
    let clientsTitle: String?
    let clientsWays: [Row]?
    let clientsNote: String?
    let clientsPianos: [Row]?
    let clientsVisits: [Row]?
    let clientsInvoices: [Row]?
    let clientsEstimates: [Row]?
    let clientsHasEstimates: Bool?
    let clientsRepeats: [Row]?
    let clientsHasRepeats: Bool?
    let clientsFormTitle: String?
    let clientsIsNew: Bool?
    let clientsCanAdd: Bool?
    let clientsName: String?
    let clientsPhone: String?
    let clientsEmail: String?
    let clientsAddress: String?
    let clientsAddressRows: [Row]?
    let clientsFormNote: String?
    let clientsCanDelete: Bool?
    let clientsAskDelete: Bool?
    let pastAsks: Bool?
    let pastText: String?
    let pastProblem: String?
    let pastHasProblem: Bool?
    let pastHas: Bool?
    let pastSummary: String?
    let pastMore: String?
    let pastHasMore: Bool?
    let pastRows: [Row]?
    let pastTrouble: [Row]?
    let pastHasTrouble: Bool?
    let pastCanAdd: Bool?
    let pastAdd: String?
    let pastDone: String?
    let pastHasDone: Bool?
    let pastBefore: [Row]?
    let pastHasBefore: Bool?
    let pastAskUndo: Bool?
    let pastUndo: String?
    let cardTitle: String?
    let cardSubtitle: String?
    let cardDue: String?
    let cardStartTitle: String?
    let cardVisitTitle: String?
    let cardCanLook: Bool?
    let cardClient: String?
    let cardClientOptions: [Option]?
    let cardNewClient: String?
    let cardHasClient: Bool?
    let cardMaker: String?
    let cardSerial: String?
    let cardYear: String?
    let cardPlace: String?
    let cardEvery: String?
    let cardEveryOptions: [Option]?
    let cardTunedBefore: String?
    let cardNext: String?
    let cardHasPhotos: Bool?
    let cardPhotos: [Row]?
    let cardVisits: [Row]?
    let serviceTitle: String?
    let serviceSubtitle: String?
    let serviceSummary: String?
    let serviceStruck: String?
    let serviceTuneTitle: String?
    let serviceCanTune: Bool?
    let serviceClient: String?
    let serviceHasClient: Bool?
    let serviceNote: String?
    let serviceTuned: Bool?
    let servicePhotos: [Row]?
    let serviceInvoiced: Bool?
    let serviceNotInvoiced: Bool?
    let serviceEstimates: [Row]?
    let serviceHasEstimates: Bool?
    let serviceCanPay: Bool?
    let serviceInvoice: [Row]?
    let invoiceTitle: String?
    let invoiceSubtitle: String?
    let invoiceClient: String?
    let invoiceClientOptions: [Option]?
    let invoiceNameless: Bool?
    let invoiceBig: String?
    let invoiceBigTitle: String?
    let invoiceStanding: String?
    let invoiceTone: Tone?
    let invoiceIsChanged: Bool?
    let invoiceLines: [Row]?
    let invoiceSums: [Row]?
    let invoiceHasSums: Bool?
    let invoicePlan: [Row]?
    let invoiceHasPlan: Bool?
    let invoiceNoPlan: Bool?
    let invoicePlanDetail: String?
    let invoiceCanRepeat: Bool?
    let invoiceRepeatTitle: String?
    let invoiceHasPaid: Bool?
    let invoicePayments: [Row]?
    let invoiceCanEdit: Bool?
    let invoiceCanShare: Bool?
    let invoiceShareTitle: String?
    let invoiceCanPay: Bool?
    let invoiceCanRemind: Bool?
    let invoicePageTitle: String?
    let invoiceNumber: String?
    let invoiceOn: String?
    let invoiceDue: String?
    let invoiceNote: String?
    let invoiceCanDelete: Bool?
    let invoiceCanCancel: Bool?
    let invoiceAskDelete: Bool?
    let invoiceAskCancel: Bool?
    let invoiceIsCancelled: Bool?
    let itemsTitle: String?
    let itemsSearch: String?
    let itemsHasMany: Bool?
    let itemsList: [Row]?
    let itemsCanTakeOff: Bool?
    let lineTitle: String?
    let lineIsItem: Bool?
    let lineIsOff: Bool?
    let lineText: String?
    let lineCount: Double?
    let lineEach: Double?
    let lineAmount: String?
    let lineUnit: String?
    let lineStep: Double?
    let lineHasTax: Bool?
    let lineTaxed: Bool?
    let lineOffKind: String?
    let lineOffPercent: Bool?
    let lineOffFixed: Bool?
    let lineOffRate: Double?
    let lineOffAmount: Double?
    let lineCanKeep: Bool?
    let payPlanTotal: String?
    let payPlanKind: String?
    let payPlanKindOptions: [Option]?
    let payPlanHasParts: Bool?
    let payPlanParts: [Row]?
    let payPlanCanAdd: Bool?
    let payPlanIsEstimate: Bool?
    let payPlanIsOver: Bool?
    let payPartTitle: String?
    let payPartComesTo: String?
    let payPartIsRest: Bool?
    let payPartIsOwn: Bool?
    let payPartKind: String?
    let payPartPercent: Bool?
    let payPartFixed: Bool?
    let payPartRate: Double?
    let payPartAmount: Double?
    let payPartUnit: String?
    let payPartStep: Double?
    let payPartDue: String?
    let estimatesNone: Bool?
    let estimatesHas: Bool?
    let estimatesSummary: String?
    let estimatesHasMany: Bool?
    let estimatesSearch: String?
    let estimatesOpen: [Row]?
    let estimatesOver: [Row]?
    let estimatesHasOver: Bool?
    let estimateTitle: String?
    let estimateTotal: String?
    let estimateStanding: String?
    let estimateTone: Tone?
    let estimateUntil: String?
    let estimateIsChanged: Bool?
    let estimateCanEdit: Bool?
    let estimateCanSend: Bool?
    let estimateCanSendAgain: Bool?
    let estimateCanAccept: Bool?
    let estimateCanAcceptEarly: Bool?
    let estimateCanDecline: Bool?
    let estimateCanReopen: Bool?
    let estimateCanInvoice: Bool?
    let estimateIsInvoiced: Bool?
    let estimateInvoice: String?
    let estimateCanDelete: Bool?
    let estimateAskDelete: Bool?
    let repeatsNone: Bool?
    let repeatsHas: Bool?
    let repeatsSummary: String?
    let repeatsList: [Row]?
    let repeatsReady: [Row]?
    let repeatsHasReady: Bool?
    let repeatTotal: String?
    let repeatStanding: String?
    let repeatTone: Tone?
    let repeatEvery: String?
    let repeatEveryOptions: [Option]?
    let repeatNext: String?
    let repeatUntil: String?
    let repeatIsReady: Bool?
    let repeatCanMakeEarly: Bool?
    let repeatIsStopped: Bool?
    let repeatCanStop: Bool?
    let repeatMade: [Row]?
    let repeatHasMade: Bool?
    let repeatCanDelete: Bool?
    let repeatAskDelete: Bool?
    let nudgeTitle: String?
    let nudgeSubtitle: String?
    let nudgeText: String?
    let nudgeLetter: String?
    let nudgeWays: [Row]?
    let paySubtitle: String?
    let payUnit: String?
    let payStep: Double?
    let payTotal: String?
    let payTotalDetail: String?
    let payIsOpen: Bool?
    let payIsPart: Bool?
    let payIsQuick: Bool?
    let payItem: String?
    let payItemOptions: [Option]?
    let payHasPrice: Bool?
    let payPrice: Double?
    let payClient: String?
    let payClientOptions: [Option]?
    let payHasOpenInvoices: Bool?
    let payOpenInvoices: [Row]?
    let payAmount: Double?
    let payRest: String?
    let payHasTips: Bool?
    let payTip: String?
    let payTipOptions: [Option]?
    let payHasOwnTip: Bool?
    let payOwnTip: Double?
    let payCanPickWay: Bool?
    let payHow: String?
    let payHowOptions: [Option]?
    let payHasCash: Bool?
    let payGiven: String?
    let payGivenOptions: [Option]?
    let payHasOwnGiven: Bool?
    let payOwnGiven: Double?
    let payHasChange: Bool?
    let payChange: String?
    let payHasCode: Bool?
    let payCodeTitle: String?
    let payNeedsVenmo: Bool?
    let payHasNote: Bool?
    let payNote: String?
    let payCanDone: Bool?
    let payDoneTitle: String?
    let payIsDone: Bool?
    let payDoneWord: String?
    let payDoneText: String?
    let paymentTitle: String?
    let paymentIsIn: Bool?
    let paymentIsBack: Bool?
    let paymentAmount: Double?
    let paymentTip: Double?
    let paymentFee: Double?
    let paymentUnit: String?
    let paymentStep: Double?
    let paymentHow: String?
    let paymentHowOptions: [Option]?
    let paymentOn: String?
    let paymentNote: String?
    let paymentCanGiveBack: Bool?
    let refundAmount: Double?
    let refundUnit: String?
    let refundStep: Double?
    let refundHow: String?
    let refundHowOptions: [Option]?
    let refundNote: String?
    let refundMost: String?
    let refundCanDone: Bool?
    let refundDoneTitle: String?
    let earningsSummary: String?
    let earningsNone: Bool?
    let earningsHas: Bool?
    let earningsMonth: String?
    let earningsYearTitle: String?
    let earningsYear: String?
    let earningsOwed: String?
    let earningsOwedDetail: String?
    let earningsOwedTone: Tone?
    let earningsShow: String?
    let earningsHasMany: Bool?
    let earningsSearch: String?
    let earningsList: [Row]?
    let earningsEmpty: String?
    let earningsReady: [Row]?
    let earningsHasReady: Bool?
    let earningsCanRemind: Bool?
    let earningsRemind: Bool?
    let earningsRefused: Bool?
    let reportPeriod: String?
    let reportPeriodOptions: [Option]?
    let reportTaken: String?
    let reportBefore: String?
    let reportSums: [Row]?
    let reportWays: [Row]?
    let reportItems: [Row]?
    let reportInvoiced: String?
    let reportHasItems: Bool?
    let reportCanExport: Bool?
    let shopName: String?
    let shopAddress: String?
    let shopAddressRows: [Row]?
    let shopPhone: String?
    let shopEmail: String?
    let shopTaxNumber: String?
    let shopTax: String?
    let shopTaxRate: Double?
    let shopHasTax: Bool?
    let shopTerms: String?
    let shopTermsOptions: [Option]?
    let shopHowToPay: String?
    let shopPaying: String?
    let shopCanVenmo: Bool?
    let shopVenmo: String?
    let shopVenmoWrong: Bool?
    let shopHasVenmo: Bool?
    let shopVenmoBusiness: Bool?
    let shopTips: String?
    let shopTipsOptions: [Option]?
    let shopCurrency: String?
    let shopCurrencyOptions: [Option]?
    let shopPrices: [Row]?
    let shopPricesDetail: String?
    let shopPriceName: String?
    let shopPriceAmount: Double?
    let shopPriceUnit: String?
    let shopPriceStep: Double?
    let shopPriceTaxed: Bool?
    let shopPriceUsual: Bool?
    let inspectionSummary: String?
    let inspectionFinish: String?
    let inspectionCanFinish: Bool?
    let inspectionHasMeasured: Bool?
    let inspectionNotMeasured: Bool?
    let inspectionMeasured: [Row]?
    let inspectionParts: [Row]?
    let partTitle: String?
    let partSubtitle: String?
    let partHow: String?
    let partHowOptions: [Option]?
    let partAgainst: String?
    let partHasAgainst: Bool?
    let partNote: String?
    let partPhotos: [Row]?
    let photoCamera: Bool?
    let photoTrouble: String?
    let photoHasTrouble: Bool?
    let photoTitle: String?
    let photoSubtitle: String?
    let photoOne: [Row]?
    let photoNote: String?
    let photoPart: String?
    let photoPartOptions: [Option]?
    let photoAskDelete: Bool?
    let dueSummary: String?
    let dueNone: Bool?
    let dueHas: Bool?
    let dueList: [Row]?
    let dueSoon: [Row]?
    let dueCanRemind: Bool?
    let dueRemind: Bool?
    let dueRefused: Bool?
    let dueUsual: String?
    let dueUsualOptions: [Option]?
    let dueTitle: String?
    let dueSubtitle: String?
    let dueText: String?
    let dueLetter: String?
    let dueWays: [Row]?
    let dueLaterOptions: [Option]?
    let dueLater: String?
    let activityTitle: String?
    let activityList: [Row]?
    let tuneWord: String?
    let tuneWhy: String?
    let tuneTone: Tone?
    let tuneStrong: Bool?
    let tuneProgress: Double?
    let tuneLetter: String?
    let tuneAccidental: String?
    let tuneOctave: String?
    let tuneNoteTone: Tone?
    let tuneCents: String?
    let tuneCentsTone: Tone?
    let tuneCentsDetail: String?
    let tuneFollowing: Bool?
    let tuneUnison: String?
    let tuneUnisonTone: Tone?
    let tuneTarget: String?
    let tuneRing: String?
    let tuneWave: String?
    let tuneWaveDetail: String?
    let tuneIsTrace: Bool?
    let tuneIsBeats: Bool?
    let tuneLocked: Bool?
    let tuneLockTitle: String?
    let tuneLockIcon: IconName?
    let tuneKeysSummary: String?
    let tuneGraph: String?
    let tuneGraphBig: Bool?
    let tuneGraphZoomed: String?
    let tuneCurveDetail: String?
    let tuneKeyDetail: String?
    let tuneTimeDetail: String?
    let tuneSpectrumDetail: String?
    let tunePartialsDetail: String?
    let tuneStiffnessDetail: String?
    let tuneSoundDetail: String?
    let tuneFilteredDetail: String?
    let tuneRisesDetail: String?
    let tuneDecisionsDetail: String?
    let tuneTraceDetail: String?
    let tuneBeatsDetail: String?
    let tuneHistory: [Row]?
    let tuneBanner: String?
    let tuneBannerButton: String?
    let tuneBannerTone: Tone?
    let tuneHasBanner: Bool?
    let tuneNeedsSweep: Bool?
    let tuneIsOpen: Bool?
    let tuneSweepWhy: String?
    let tuneSweepButton: String?
    let tuneCheckTitle: String?
    let tuneHasCheck: Bool?
    let tuneStep: String?
    let tuneHasStep: Bool?
    let tuneDecisions: [Row]?
    let sweepPass: String?
    let sweepCount: String?
    let sweepTime: String?
    let sweepPerKey: String?
    let sweepKey: String?
    let sweepKeyState: String?
    let sweepKeyTone: Tone?
    let sweepPartials: String?
    let sweepStiffness: String?
    let sweepFit: String?
    let sweepTries: String?
    let sweepMessage: String?
    let sweepMessageTone: Tone?
    let sweepStiffnessTitle: String?
    let sweepCurveTitle: String?
    let sweepCurveState: String?
    let sweepCurveTone: Tone?
    let sweepLocked: Bool?
    let sweepUnlocked: Bool?
    let sweepCanLock: Bool?
    let sweepHasWeak: Bool?
    let checkKey: String?
    let checkKeyDetail: String?
    let checkIntervals: [Option]?
    let checkInterval: String?
    let checkTitle: String?
    let checkExpected: String?
    let checkHeard: String?
    let checkHeardTone: Tone?
    let checkSure: String?
    let checkVerdict: String?
    let checkVerdictTone: Tone?
    let checkOffBy: Double?
    let checkOffByShown: String?
    let checkSaved: [Row]?
    let octaveName: String?
    let octaveWidth: String?
    let octaveWidthTone: Tone?
    let octaveWidthDetail: String?
    let octaveStage: String?
    let octaveStageTone: Tone?
    let octaveVerdict: String?
    let octavePairs: [Row]?
    let octaveGuide: [Row]?
    let octaveHas: Bool?
    let octaveNone: Bool?
    let octaveLog: [Row]?
    let octaveTestKey: String?
    let octaveTestWidth: Double?
    let octaveTestWidthShown: String?
    let clientTitle: String?
    let clientSubtitle: String?
    let clientVisit: String?
    let clientVisits: [Option]?
    let clientView: String?
    let clientPresenting: Bool?
    let clientWorking: Bool?
    let clientAverageTitle: String?
    let clientAverage: String?
    let clientAverageDetail: String?
    let clientWithin: String?
    let clientWithinDetail: String?
    let clientClean: String?
    let clientCleanDetail: String?
    let clientHas: Bool?
    let clientNone: Bool?
    let clientPlaying: String?
    let clientPlayTitle: String?
    let clientPlayIcon: IconName?
    let clientSelfTitle: String?
    let clientSelfProgress: String?
    let clientSelfKey: String?
    let clientSelfWhere: String?
    let clientSelfMessage: String?
    let clientSelfTone: Tone?
    let clientSelfRunning: Bool?
    let clientSelfDone: Bool?
    let clientSelfResults: [Row]?
    let clientSelfCanSend: Bool?
    let methodsCurve: String?
    let methodsCurveOptions: [Option]?
    let methodsCurveText: String?
    let methodsKeyboardFit: String?
    let methodsKeyboardFitOptions: [Option]?
    let methodsKeyboardFitText: String?
    let methodsStringFit: String?
    let methodsStringFitOptions: [Option]?
    let methodsStringFitText: String?
    let methodsShowSweep: Bool?
    let methodsHasSweep: Bool?
    let methodsSweepDetail: String?
    let methodsCurveName: String?
    let methodsChanged: Bool?
    let planTemperament: String?
    let planTemperamentOptions: [Option]?
    let planTemperamentName: String?
    let planTemperamentText: String?
    let planTemperamentGraph: String?
    let planTemperamentCents: String?
    let planRaise: String?
    let planRaiseOptions: [Option]?
    let planRaiseName: String?
    let planRaiseText: String?
    let planRaiseGraph: String?
    let planRaiseOn: Bool?
    let planCap: String?
    let planKind: String?
    let planRaiseWarning: String?
    let planHasRaiseWarning: Bool?
    let planOrder: String?
    let planOrderOptions: [Option]?
    let planOrderText: String?
    let planChanged: Bool?
    let stepsTitle: String?
    let stepsList: [Row]?
    let lastHeadline: String?
    let lastSummary: String?
    let lastHas: Bool?
    let lastNone: Bool?
    let lastMethods: [Row]?
    let settingsA4: Double?
    let settingsCurve: String?
    let settingsTemperament: String?
    let settingsTemperamentOptions: [Option]?
    let settingsTheme: String?
    let settingsLanguage: String?
    let settingsLanguageOptions: [Option]?
    let settingsHasLanguages: Bool?
    let settingsKeyNames: String?
    let settingsKeyNamesOptions: [Option]?
    let settingsNewDetector: Bool?
    let settingsNewPianos: String?
    let settingsStorage: String?
    let settingsVersion: String?
    let settingsScreens: String?
    let settingsServer: String?
    let settingsAccountTitle: String?
    let settingsAccountText: String?
    let settingsSignedIn: Bool?
    let settingsSignedOut: Bool?
    let settingsCanSignIn: Bool?
    let settingsCanSync: Bool?
    let settingsFiles: String?
    let settingsMobileData: Bool?
    let settingsAsksMobileData: Bool?
    let settingsFilesOnly: Bool?
    let testKey: String?
    let testKeyOptions: [Option]?
    let testStrings: String?
    let testOff: Double?
    let testOffShown: String?
    let testSpread: Double?
    let testSpreadShown: String?
    let recordingSession: String?
    let recordingCondition: String?
    let recordingParts: [Row]?
    let recordingTotal: String?
    let recordingRunning: Bool?
    let recordingIdle: Bool?
    let recordingBig: String?
    let recordingHow: String?
    let recordingProgress: String?
    let recordingMessage: String?
    let recordingMessageTone: Tone?
    let recordingNeedsReady: Bool?
    let recordingNeedsDone: Bool?
    let newsUnread: Bool?
    let newsList: [Row]?
    let areasList: [Row]?
    enum CodingKeys: String, CodingKey {
        case appMicOn = "app.micOn"
        case appMicTitle = "app.micTitle"
        case appMicIcon = "app.micIcon"
        case appNotice = "app.notice"
        case appHasNotice = "app.hasNotice"
        case appTestPiano = "app.testPiano"
        case todayDate = "today.date"
        case todayIsWorking = "today.isWorking"
        case todayVisit = "today.visit"
        case todayStruck = "today.struck"
        case todayPianos = "today.pianos"
        case todayDue = "today.due"
        case todayUnpaid = "today.unpaid"
        case todayHasUnpaid = "today.hasUnpaid"
        case todayReady = "today.ready"
        case todayHasReady = "today.hasReady"
        case todayLately = "today.lately"
        case todayHasLately = "today.hasLately"
        case pianosList = "pianos.list"
        case pianosSearch = "pianos.search"
        case pianosHasMany = "pianos.hasMany"
        case pianoName = "piano.name"
        case pianoVisit = "piano.visit"
        case pianoList = "piano.list"
        case pianoSearch = "piano.search"
        case pianoHasMany = "piano.hasMany"
        case pianoCanGoOn = "piano.canGoOn"
        case pianoNewName = "piano.newName"
        case pianoNewPlainLow = "piano.newPlainLow"
        case pianoNewPlainLowOptions = "piano.newPlainLowOptions"
        case pianoRename = "piano.rename"
        case pianoA4 = "piano.a4"
        case pianoStrings = "piano.strings"
        case pianoPlainLow = "piano.plainLow"
        case pianoPlainLowOptions = "piano.plainLowOptions"
        case pianoVisitInfo = "piano.visitInfo"
        case pianoAskNewVisit = "piano.askNewVisit"
        case pianoWrongPiano = "piano.wrongPiano"
        case pianoHasWrongPiano = "piano.hasWrongPiano"
        case pianoMoveIntro = "piano.moveIntro"
        case pianoMoveGroups = "piano.moveGroups"
        case pianoMoveTo = "piano.moveTo"
        case pianoMoveToOptions = "piano.moveToOptions"
        case pianoCanMove = "piano.canMove"
        case clientsNone = "clients.none"
        case clientsHas = "clients.has"
        case clientsSearch = "clients.search"
        case clientsList = "clients.list"
        case clientsTitle = "clients.title"
        case clientsWays = "clients.ways"
        case clientsNote = "clients.note"
        case clientsPianos = "clients.pianos"
        case clientsVisits = "clients.visits"
        case clientsInvoices = "clients.invoices"
        case clientsEstimates = "clients.estimates"
        case clientsHasEstimates = "clients.hasEstimates"
        case clientsRepeats = "clients.repeats"
        case clientsHasRepeats = "clients.hasRepeats"
        case clientsFormTitle = "clients.formTitle"
        case clientsIsNew = "clients.isNew"
        case clientsCanAdd = "clients.canAdd"
        case clientsName = "clients.name"
        case clientsPhone = "clients.phone"
        case clientsEmail = "clients.email"
        case clientsAddress = "clients.address"
        case clientsAddressRows = "clients.addressRows"
        case clientsFormNote = "clients.formNote"
        case clientsCanDelete = "clients.canDelete"
        case clientsAskDelete = "clients.askDelete"
        case pastAsks = "past.asks"
        case pastText = "past.text"
        case pastProblem = "past.problem"
        case pastHasProblem = "past.hasProblem"
        case pastHas = "past.has"
        case pastSummary = "past.summary"
        case pastMore = "past.more"
        case pastHasMore = "past.hasMore"
        case pastRows = "past.rows"
        case pastTrouble = "past.trouble"
        case pastHasTrouble = "past.hasTrouble"
        case pastCanAdd = "past.canAdd"
        case pastAdd = "past.add"
        case pastDone = "past.done"
        case pastHasDone = "past.hasDone"
        case pastBefore = "past.before"
        case pastHasBefore = "past.hasBefore"
        case pastAskUndo = "past.askUndo"
        case pastUndo = "past.undo"
        case cardTitle = "card.title"
        case cardSubtitle = "card.subtitle"
        case cardDue = "card.due"
        case cardStartTitle = "card.startTitle"
        case cardVisitTitle = "card.visitTitle"
        case cardCanLook = "card.canLook"
        case cardClient = "card.client"
        case cardClientOptions = "card.clientOptions"
        case cardNewClient = "card.newClient"
        case cardHasClient = "card.hasClient"
        case cardMaker = "card.maker"
        case cardSerial = "card.serial"
        case cardYear = "card.year"
        case cardPlace = "card.place"
        case cardEvery = "card.every"
        case cardEveryOptions = "card.everyOptions"
        case cardTunedBefore = "card.tunedBefore"
        case cardNext = "card.next"
        case cardHasPhotos = "card.hasPhotos"
        case cardPhotos = "card.photos"
        case cardVisits = "card.visits"
        case serviceTitle = "service.title"
        case serviceSubtitle = "service.subtitle"
        case serviceSummary = "service.summary"
        case serviceStruck = "service.struck"
        case serviceTuneTitle = "service.tuneTitle"
        case serviceCanTune = "service.canTune"
        case serviceClient = "service.client"
        case serviceHasClient = "service.hasClient"
        case serviceNote = "service.note"
        case serviceTuned = "service.tuned"
        case servicePhotos = "service.photos"
        case serviceInvoiced = "service.invoiced"
        case serviceNotInvoiced = "service.notInvoiced"
        case serviceEstimates = "service.estimates"
        case serviceHasEstimates = "service.hasEstimates"
        case serviceCanPay = "service.canPay"
        case serviceInvoice = "service.invoice"
        case invoiceTitle = "invoice.title"
        case invoiceSubtitle = "invoice.subtitle"
        case invoiceClient = "invoice.client"
        case invoiceClientOptions = "invoice.clientOptions"
        case invoiceNameless = "invoice.nameless"
        case invoiceBig = "invoice.big"
        case invoiceBigTitle = "invoice.bigTitle"
        case invoiceStanding = "invoice.standing"
        case invoiceTone = "invoice.tone"
        case invoiceIsChanged = "invoice.isChanged"
        case invoiceLines = "invoice.lines"
        case invoiceSums = "invoice.sums"
        case invoiceHasSums = "invoice.hasSums"
        case invoicePlan = "invoice.plan"
        case invoiceHasPlan = "invoice.hasPlan"
        case invoiceNoPlan = "invoice.noPlan"
        case invoicePlanDetail = "invoice.planDetail"
        case invoiceCanRepeat = "invoice.canRepeat"
        case invoiceRepeatTitle = "invoice.repeatTitle"
        case invoiceHasPaid = "invoice.hasPaid"
        case invoicePayments = "invoice.payments"
        case invoiceCanEdit = "invoice.canEdit"
        case invoiceCanShare = "invoice.canShare"
        case invoiceShareTitle = "invoice.shareTitle"
        case invoiceCanPay = "invoice.canPay"
        case invoiceCanRemind = "invoice.canRemind"
        case invoicePageTitle = "invoice.pageTitle"
        case invoiceNumber = "invoice.number"
        case invoiceOn = "invoice.on"
        case invoiceDue = "invoice.due"
        case invoiceNote = "invoice.note"
        case invoiceCanDelete = "invoice.canDelete"
        case invoiceCanCancel = "invoice.canCancel"
        case invoiceAskDelete = "invoice.askDelete"
        case invoiceAskCancel = "invoice.askCancel"
        case invoiceIsCancelled = "invoice.isCancelled"
        case itemsTitle = "items.title"
        case itemsSearch = "items.search"
        case itemsHasMany = "items.hasMany"
        case itemsList = "items.list"
        case itemsCanTakeOff = "items.canTakeOff"
        case lineTitle = "line.title"
        case lineIsItem = "line.isItem"
        case lineIsOff = "line.isOff"
        case lineText = "line.text"
        case lineCount = "line.count"
        case lineEach = "line.each"
        case lineAmount = "line.amount"
        case lineUnit = "line.unit"
        case lineStep = "line.step"
        case lineHasTax = "line.hasTax"
        case lineTaxed = "line.taxed"
        case lineOffKind = "line.offKind"
        case lineOffPercent = "line.offPercent"
        case lineOffFixed = "line.offFixed"
        case lineOffRate = "line.offRate"
        case lineOffAmount = "line.offAmount"
        case lineCanKeep = "line.canKeep"
        case payPlanTotal = "payPlan.total"
        case payPlanKind = "payPlan.kind"
        case payPlanKindOptions = "payPlan.kindOptions"
        case payPlanHasParts = "payPlan.hasParts"
        case payPlanParts = "payPlan.parts"
        case payPlanCanAdd = "payPlan.canAdd"
        case payPlanIsEstimate = "payPlan.isEstimate"
        case payPlanIsOver = "payPlan.isOver"
        case payPartTitle = "payPart.title"
        case payPartComesTo = "payPart.comesTo"
        case payPartIsRest = "payPart.isRest"
        case payPartIsOwn = "payPart.isOwn"
        case payPartKind = "payPart.kind"
        case payPartPercent = "payPart.percent"
        case payPartFixed = "payPart.fixed"
        case payPartRate = "payPart.rate"
        case payPartAmount = "payPart.amount"
        case payPartUnit = "payPart.unit"
        case payPartStep = "payPart.step"
        case payPartDue = "payPart.due"
        case estimatesNone = "estimates.none"
        case estimatesHas = "estimates.has"
        case estimatesSummary = "estimates.summary"
        case estimatesHasMany = "estimates.hasMany"
        case estimatesSearch = "estimates.search"
        case estimatesOpen = "estimates.open"
        case estimatesOver = "estimates.over"
        case estimatesHasOver = "estimates.hasOver"
        case estimateTitle = "estimate.title"
        case estimateTotal = "estimate.total"
        case estimateStanding = "estimate.standing"
        case estimateTone = "estimate.tone"
        case estimateUntil = "estimate.until"
        case estimateIsChanged = "estimate.isChanged"
        case estimateCanEdit = "estimate.canEdit"
        case estimateCanSend = "estimate.canSend"
        case estimateCanSendAgain = "estimate.canSendAgain"
        case estimateCanAccept = "estimate.canAccept"
        case estimateCanAcceptEarly = "estimate.canAcceptEarly"
        case estimateCanDecline = "estimate.canDecline"
        case estimateCanReopen = "estimate.canReopen"
        case estimateCanInvoice = "estimate.canInvoice"
        case estimateIsInvoiced = "estimate.isInvoiced"
        case estimateInvoice = "estimate.invoice"
        case estimateCanDelete = "estimate.canDelete"
        case estimateAskDelete = "estimate.askDelete"
        case repeatsNone = "repeats.none"
        case repeatsHas = "repeats.has"
        case repeatsSummary = "repeats.summary"
        case repeatsList = "repeats.list"
        case repeatsReady = "repeats.ready"
        case repeatsHasReady = "repeats.hasReady"
        case repeatTotal = "repeat.total"
        case repeatStanding = "repeat.standing"
        case repeatTone = "repeat.tone"
        case repeatEvery = "repeat.every"
        case repeatEveryOptions = "repeat.everyOptions"
        case repeatNext = "repeat.next"
        case repeatUntil = "repeat.until"
        case repeatIsReady = "repeat.isReady"
        case repeatCanMakeEarly = "repeat.canMakeEarly"
        case repeatIsStopped = "repeat.isStopped"
        case repeatCanStop = "repeat.canStop"
        case repeatMade = "repeat.made"
        case repeatHasMade = "repeat.hasMade"
        case repeatCanDelete = "repeat.canDelete"
        case repeatAskDelete = "repeat.askDelete"
        case nudgeTitle = "nudge.title"
        case nudgeSubtitle = "nudge.subtitle"
        case nudgeText = "nudge.text"
        case nudgeLetter = "nudge.letter"
        case nudgeWays = "nudge.ways"
        case paySubtitle = "pay.subtitle"
        case payUnit = "pay.unit"
        case payStep = "pay.step"
        case payTotal = "pay.total"
        case payTotalDetail = "pay.totalDetail"
        case payIsOpen = "pay.isOpen"
        case payIsPart = "pay.isPart"
        case payIsQuick = "pay.isQuick"
        case payItem = "pay.item"
        case payItemOptions = "pay.itemOptions"
        case payHasPrice = "pay.hasPrice"
        case payPrice = "pay.price"
        case payClient = "pay.client"
        case payClientOptions = "pay.clientOptions"
        case payHasOpenInvoices = "pay.hasOpenInvoices"
        case payOpenInvoices = "pay.openInvoices"
        case payAmount = "pay.amount"
        case payRest = "pay.rest"
        case payHasTips = "pay.hasTips"
        case payTip = "pay.tip"
        case payTipOptions = "pay.tipOptions"
        case payHasOwnTip = "pay.hasOwnTip"
        case payOwnTip = "pay.ownTip"
        case payCanPickWay = "pay.canPickWay"
        case payHow = "pay.how"
        case payHowOptions = "pay.howOptions"
        case payHasCash = "pay.hasCash"
        case payGiven = "pay.given"
        case payGivenOptions = "pay.givenOptions"
        case payHasOwnGiven = "pay.hasOwnGiven"
        case payOwnGiven = "pay.ownGiven"
        case payHasChange = "pay.hasChange"
        case payChange = "pay.change"
        case payHasCode = "pay.hasCode"
        case payCodeTitle = "pay.codeTitle"
        case payNeedsVenmo = "pay.needsVenmo"
        case payHasNote = "pay.hasNote"
        case payNote = "pay.note"
        case payCanDone = "pay.canDone"
        case payDoneTitle = "pay.doneTitle"
        case payIsDone = "pay.isDone"
        case payDoneWord = "pay.doneWord"
        case payDoneText = "pay.doneText"
        case paymentTitle = "payment.title"
        case paymentIsIn = "payment.isIn"
        case paymentIsBack = "payment.isBack"
        case paymentAmount = "payment.amount"
        case paymentTip = "payment.tip"
        case paymentFee = "payment.fee"
        case paymentUnit = "payment.unit"
        case paymentStep = "payment.step"
        case paymentHow = "payment.how"
        case paymentHowOptions = "payment.howOptions"
        case paymentOn = "payment.on"
        case paymentNote = "payment.note"
        case paymentCanGiveBack = "payment.canGiveBack"
        case refundAmount = "refund.amount"
        case refundUnit = "refund.unit"
        case refundStep = "refund.step"
        case refundHow = "refund.how"
        case refundHowOptions = "refund.howOptions"
        case refundNote = "refund.note"
        case refundMost = "refund.most"
        case refundCanDone = "refund.canDone"
        case refundDoneTitle = "refund.doneTitle"
        case earningsSummary = "earnings.summary"
        case earningsNone = "earnings.none"
        case earningsHas = "earnings.has"
        case earningsMonth = "earnings.month"
        case earningsYearTitle = "earnings.yearTitle"
        case earningsYear = "earnings.year"
        case earningsOwed = "earnings.owed"
        case earningsOwedDetail = "earnings.owedDetail"
        case earningsOwedTone = "earnings.owedTone"
        case earningsShow = "earnings.show"
        case earningsHasMany = "earnings.hasMany"
        case earningsSearch = "earnings.search"
        case earningsList = "earnings.list"
        case earningsEmpty = "earnings.empty"
        case earningsReady = "earnings.ready"
        case earningsHasReady = "earnings.hasReady"
        case earningsCanRemind = "earnings.canRemind"
        case earningsRemind = "earnings.remind"
        case earningsRefused = "earnings.refused"
        case reportPeriod = "report.period"
        case reportPeriodOptions = "report.periodOptions"
        case reportTaken = "report.taken"
        case reportBefore = "report.before"
        case reportSums = "report.sums"
        case reportWays = "report.ways"
        case reportItems = "report.items"
        case reportInvoiced = "report.invoiced"
        case reportHasItems = "report.hasItems"
        case reportCanExport = "report.canExport"
        case shopName = "shop.name"
        case shopAddress = "shop.address"
        case shopAddressRows = "shop.addressRows"
        case shopPhone = "shop.phone"
        case shopEmail = "shop.email"
        case shopTaxNumber = "shop.taxNumber"
        case shopTax = "shop.tax"
        case shopTaxRate = "shop.taxRate"
        case shopHasTax = "shop.hasTax"
        case shopTerms = "shop.terms"
        case shopTermsOptions = "shop.termsOptions"
        case shopHowToPay = "shop.howToPay"
        case shopPaying = "shop.paying"
        case shopCanVenmo = "shop.canVenmo"
        case shopVenmo = "shop.venmo"
        case shopVenmoWrong = "shop.venmoWrong"
        case shopHasVenmo = "shop.hasVenmo"
        case shopVenmoBusiness = "shop.venmoBusiness"
        case shopTips = "shop.tips"
        case shopTipsOptions = "shop.tipsOptions"
        case shopCurrency = "shop.currency"
        case shopCurrencyOptions = "shop.currencyOptions"
        case shopPrices = "shop.prices"
        case shopPricesDetail = "shop.pricesDetail"
        case shopPriceName = "shop.priceName"
        case shopPriceAmount = "shop.priceAmount"
        case shopPriceUnit = "shop.priceUnit"
        case shopPriceStep = "shop.priceStep"
        case shopPriceTaxed = "shop.priceTaxed"
        case shopPriceUsual = "shop.priceUsual"
        case inspectionSummary = "inspection.summary"
        case inspectionFinish = "inspection.finish"
        case inspectionCanFinish = "inspection.canFinish"
        case inspectionHasMeasured = "inspection.hasMeasured"
        case inspectionNotMeasured = "inspection.notMeasured"
        case inspectionMeasured = "inspection.measured"
        case inspectionParts = "inspection.parts"
        case partTitle = "part.title"
        case partSubtitle = "part.subtitle"
        case partHow = "part.how"
        case partHowOptions = "part.howOptions"
        case partAgainst = "part.against"
        case partHasAgainst = "part.hasAgainst"
        case partNote = "part.note"
        case partPhotos = "part.photos"
        case photoCamera = "photo.camera"
        case photoTrouble = "photo.trouble"
        case photoHasTrouble = "photo.hasTrouble"
        case photoTitle = "photo.title"
        case photoSubtitle = "photo.subtitle"
        case photoOne = "photo.one"
        case photoNote = "photo.note"
        case photoPart = "photo.part"
        case photoPartOptions = "photo.partOptions"
        case photoAskDelete = "photo.askDelete"
        case dueSummary = "due.summary"
        case dueNone = "due.none"
        case dueHas = "due.has"
        case dueList = "due.list"
        case dueSoon = "due.soon"
        case dueCanRemind = "due.canRemind"
        case dueRemind = "due.remind"
        case dueRefused = "due.refused"
        case dueUsual = "due.usual"
        case dueUsualOptions = "due.usualOptions"
        case dueTitle = "due.title"
        case dueSubtitle = "due.subtitle"
        case dueText = "due.text"
        case dueLetter = "due.letter"
        case dueWays = "due.ways"
        case dueLaterOptions = "due.laterOptions"
        case dueLater = "due.later"
        case activityTitle = "activity.title"
        case activityList = "activity.list"
        case tuneWord = "tune.word"
        case tuneWhy = "tune.why"
        case tuneTone = "tune.tone"
        case tuneStrong = "tune.strong"
        case tuneProgress = "tune.progress"
        case tuneLetter = "tune.letter"
        case tuneAccidental = "tune.accidental"
        case tuneOctave = "tune.octave"
        case tuneNoteTone = "tune.noteTone"
        case tuneCents = "tune.cents"
        case tuneCentsTone = "tune.centsTone"
        case tuneCentsDetail = "tune.centsDetail"
        case tuneFollowing = "tune.following"
        case tuneUnison = "tune.unison"
        case tuneUnisonTone = "tune.unisonTone"
        case tuneTarget = "tune.target"
        case tuneRing = "tune.ring"
        case tuneWave = "tune.wave"
        case tuneWaveDetail = "tune.waveDetail"
        case tuneIsTrace = "tune.isTrace"
        case tuneIsBeats = "tune.isBeats"
        case tuneLocked = "tune.locked"
        case tuneLockTitle = "tune.lockTitle"
        case tuneLockIcon = "tune.lockIcon"
        case tuneKeysSummary = "tune.keysSummary"
        case tuneGraph = "tune.graph"
        case tuneGraphBig = "tune.graphBig"
        case tuneGraphZoomed = "tune.graphZoomed"
        case tuneCurveDetail = "tune.curveDetail"
        case tuneKeyDetail = "tune.keyDetail"
        case tuneTimeDetail = "tune.timeDetail"
        case tuneSpectrumDetail = "tune.spectrumDetail"
        case tunePartialsDetail = "tune.partialsDetail"
        case tuneStiffnessDetail = "tune.stiffnessDetail"
        case tuneSoundDetail = "tune.soundDetail"
        case tuneFilteredDetail = "tune.filteredDetail"
        case tuneRisesDetail = "tune.risesDetail"
        case tuneDecisionsDetail = "tune.decisionsDetail"
        case tuneTraceDetail = "tune.traceDetail"
        case tuneBeatsDetail = "tune.beatsDetail"
        case tuneHistory = "tune.history"
        case tuneBanner = "tune.banner"
        case tuneBannerButton = "tune.bannerButton"
        case tuneBannerTone = "tune.bannerTone"
        case tuneHasBanner = "tune.hasBanner"
        case tuneNeedsSweep = "tune.needsSweep"
        case tuneIsOpen = "tune.isOpen"
        case tuneSweepWhy = "tune.sweepWhy"
        case tuneSweepButton = "tune.sweepButton"
        case tuneCheckTitle = "tune.checkTitle"
        case tuneHasCheck = "tune.hasCheck"
        case tuneStep = "tune.step"
        case tuneHasStep = "tune.hasStep"
        case tuneDecisions = "tune.decisions"
        case sweepPass = "sweep.pass"
        case sweepCount = "sweep.count"
        case sweepTime = "sweep.time"
        case sweepPerKey = "sweep.perKey"
        case sweepKey = "sweep.key"
        case sweepKeyState = "sweep.keyState"
        case sweepKeyTone = "sweep.keyTone"
        case sweepPartials = "sweep.partials"
        case sweepStiffness = "sweep.stiffness"
        case sweepFit = "sweep.fit"
        case sweepTries = "sweep.tries"
        case sweepMessage = "sweep.message"
        case sweepMessageTone = "sweep.messageTone"
        case sweepStiffnessTitle = "sweep.stiffnessTitle"
        case sweepCurveTitle = "sweep.curveTitle"
        case sweepCurveState = "sweep.curveState"
        case sweepCurveTone = "sweep.curveTone"
        case sweepLocked = "sweep.locked"
        case sweepUnlocked = "sweep.unlocked"
        case sweepCanLock = "sweep.canLock"
        case sweepHasWeak = "sweep.hasWeak"
        case checkKey = "check.key"
        case checkKeyDetail = "check.keyDetail"
        case checkIntervals = "check.intervals"
        case checkInterval = "check.interval"
        case checkTitle = "check.title"
        case checkExpected = "check.expected"
        case checkHeard = "check.heard"
        case checkHeardTone = "check.heardTone"
        case checkSure = "check.sure"
        case checkVerdict = "check.verdict"
        case checkVerdictTone = "check.verdictTone"
        case checkOffBy = "check.offBy"
        case checkOffByShown = "check.offByShown"
        case checkSaved = "check.saved"
        case octaveName = "octave.name"
        case octaveWidth = "octave.width"
        case octaveWidthTone = "octave.widthTone"
        case octaveWidthDetail = "octave.widthDetail"
        case octaveStage = "octave.stage"
        case octaveStageTone = "octave.stageTone"
        case octaveVerdict = "octave.verdict"
        case octavePairs = "octave.pairs"
        case octaveGuide = "octave.guide"
        case octaveHas = "octave.has"
        case octaveNone = "octave.none"
        case octaveLog = "octave.log"
        case octaveTestKey = "octave.testKey"
        case octaveTestWidth = "octave.testWidth"
        case octaveTestWidthShown = "octave.testWidthShown"
        case clientTitle = "client.title"
        case clientSubtitle = "client.subtitle"
        case clientVisit = "client.visit"
        case clientVisits = "client.visits"
        case clientView = "client.view"
        case clientPresenting = "client.presenting"
        case clientWorking = "client.working"
        case clientAverageTitle = "client.averageTitle"
        case clientAverage = "client.average"
        case clientAverageDetail = "client.averageDetail"
        case clientWithin = "client.within"
        case clientWithinDetail = "client.withinDetail"
        case clientClean = "client.clean"
        case clientCleanDetail = "client.cleanDetail"
        case clientHas = "client.has"
        case clientNone = "client.none"
        case clientPlaying = "client.playing"
        case clientPlayTitle = "client.playTitle"
        case clientPlayIcon = "client.playIcon"
        case clientSelfTitle = "client.selfTitle"
        case clientSelfProgress = "client.selfProgress"
        case clientSelfKey = "client.selfKey"
        case clientSelfWhere = "client.selfWhere"
        case clientSelfMessage = "client.selfMessage"
        case clientSelfTone = "client.selfTone"
        case clientSelfRunning = "client.selfRunning"
        case clientSelfDone = "client.selfDone"
        case clientSelfResults = "client.selfResults"
        case clientSelfCanSend = "client.selfCanSend"
        case methodsCurve = "methods.curve"
        case methodsCurveOptions = "methods.curveOptions"
        case methodsCurveText = "methods.curveText"
        case methodsKeyboardFit = "methods.keyboardFit"
        case methodsKeyboardFitOptions = "methods.keyboardFitOptions"
        case methodsKeyboardFitText = "methods.keyboardFitText"
        case methodsStringFit = "methods.stringFit"
        case methodsStringFitOptions = "methods.stringFitOptions"
        case methodsStringFitText = "methods.stringFitText"
        case methodsShowSweep = "methods.showSweep"
        case methodsHasSweep = "methods.hasSweep"
        case methodsSweepDetail = "methods.sweepDetail"
        case methodsCurveName = "methods.curveName"
        case methodsChanged = "methods.changed"
        case planTemperament = "plan.temperament"
        case planTemperamentOptions = "plan.temperamentOptions"
        case planTemperamentName = "plan.temperamentName"
        case planTemperamentText = "plan.temperamentText"
        case planTemperamentGraph = "plan.temperamentGraph"
        case planTemperamentCents = "plan.temperamentCents"
        case planRaise = "plan.raise"
        case planRaiseOptions = "plan.raiseOptions"
        case planRaiseName = "plan.raiseName"
        case planRaiseText = "plan.raiseText"
        case planRaiseGraph = "plan.raiseGraph"
        case planRaiseOn = "plan.raiseOn"
        case planCap = "plan.cap"
        case planKind = "plan.kind"
        case planRaiseWarning = "plan.raiseWarning"
        case planHasRaiseWarning = "plan.hasRaiseWarning"
        case planOrder = "plan.order"
        case planOrderOptions = "plan.orderOptions"
        case planOrderText = "plan.orderText"
        case planChanged = "plan.changed"
        case stepsTitle = "steps.title"
        case stepsList = "steps.list"
        case lastHeadline = "last.headline"
        case lastSummary = "last.summary"
        case lastHas = "last.has"
        case lastNone = "last.none"
        case lastMethods = "last.methods"
        case settingsA4 = "settings.a4"
        case settingsCurve = "settings.curve"
        case settingsTemperament = "settings.temperament"
        case settingsTemperamentOptions = "settings.temperamentOptions"
        case settingsTheme = "settings.theme"
        case settingsLanguage = "settings.language"
        case settingsLanguageOptions = "settings.languageOptions"
        case settingsHasLanguages = "settings.hasLanguages"
        case settingsKeyNames = "settings.keyNames"
        case settingsKeyNamesOptions = "settings.keyNamesOptions"
        case settingsNewDetector = "settings.newDetector"
        case settingsNewPianos = "settings.newPianos"
        case settingsStorage = "settings.storage"
        case settingsVersion = "settings.version"
        case settingsScreens = "settings.screens"
        case settingsServer = "settings.server"
        case settingsAccountTitle = "settings.accountTitle"
        case settingsAccountText = "settings.accountText"
        case settingsSignedIn = "settings.signedIn"
        case settingsSignedOut = "settings.signedOut"
        case settingsCanSignIn = "settings.canSignIn"
        case settingsCanSync = "settings.canSync"
        case settingsFiles = "settings.files"
        case settingsMobileData = "settings.mobileData"
        case settingsAsksMobileData = "settings.asksMobileData"
        case settingsFilesOnly = "settings.filesOnly"
        case testKey = "test.key"
        case testKeyOptions = "test.keyOptions"
        case testStrings = "test.strings"
        case testOff = "test.off"
        case testOffShown = "test.offShown"
        case testSpread = "test.spread"
        case testSpreadShown = "test.spreadShown"
        case recordingSession = "recording.session"
        case recordingCondition = "recording.condition"
        case recordingParts = "recording.parts"
        case recordingTotal = "recording.total"
        case recordingRunning = "recording.running"
        case recordingIdle = "recording.idle"
        case recordingBig = "recording.big"
        case recordingHow = "recording.how"
        case recordingProgress = "recording.progress"
        case recordingMessage = "recording.message"
        case recordingMessageTone = "recording.messageTone"
        case recordingNeedsReady = "recording.needsReady"
        case recordingNeedsDone = "recording.needsDone"
        case newsUnread = "news.unread"
        case newsList = "news.list"
        case areasList = "areas.list"
    }
}

enum ActionName: String, Codable {
    case appOpen = "app.open"
    case appClose = "app.close"
    case appTab = "app.tab"
    case appLeave = "app.leave"
    case appToggleMic = "app.toggleMic"
    case appShowWrongPiano = "app.showWrongPiano"
    case appClearNotice = "app.clearNotice"
    case newsToggle = "news.toggle"
    case todayGoOn = "today.goOn"
    case todayOpenVisit = "today.openVisit"
    case pianosSetSearch = "pianos.setSearch"
    case pianoOpen = "piano.open"
    case pianoSetNewName = "piano.setNewName"
    case pianoSetNewPlainLow = "piano.setNewPlainLow"
    case pianoAdd = "piano.add"
    case pianoSetName = "piano.setName"
    case pianoSetPlainLow = "piano.setPlainLow"
    case pianoSetA4 = "piano.setA4"
    case pianoExport = "piano.export"
    case pianoAskNewVisit = "piano.askNewVisit"
    case pianoCancelNewVisit = "piano.cancelNewVisit"
    case pianoStartVisit = "piano.startVisit"
    case pianoToggleMoveGroup = "piano.toggleMoveGroup"
    case pianoSetMoveTo = "piano.setMoveTo"
    case pianoMove = "piano.move"
    case pianoSetSearch = "piano.setSearch"
    case pianoGoOn = "piano.goOn"
    case pianoKeepStrikes = "piano.keepStrikes"
    case clientsSetSearch = "clients.setSearch"
    case clientsOpen = "clients.open"
    case clientsNew = "clients.new"
    case clientsNewForPiano = "clients.newForPiano"
    case clientsEdit = "clients.edit"
    case clientsSetName = "clients.setName"
    case clientsSetPhone = "clients.setPhone"
    case clientsSetEmail = "clients.setEmail"
    case clientsSetAddress = "clients.setAddress"
    case clientsPickAddress = "clients.pickAddress"
    case clientsSetNote = "clients.setNote"
    case clientsAdd = "clients.add"
    case clientsAskDelete = "clients.askDelete"
    case clientsKeep = "clients.keep"
    case clientsDelete = "clients.delete"
    case clientsReach = "clients.reach"
    case clientsAddPiano = "clients.addPiano"
    case pastSetText = "past.setText"
    case pastPickFile = "past.pickFile"
    case pastChange = "past.change"
    case pastAdd = "past.add"
    case pastAskUndo = "past.askUndo"
    case pastUndo = "past.undo"
    case pastKeep = "past.keep"
    case cardOpen = "card.open"
    case cardStart = "card.start"
    case cardVisit = "card.visit"
    case cardLook = "card.look"
    case cardOpenSelfCheck = "card.openSelfCheck"
    case cardSetClient = "card.setClient"
    case cardSetNewClient = "card.setNewClient"
    case cardOpenClient = "card.openClient"
    case cardSetMaker = "card.setMaker"
    case cardSetSerial = "card.setSerial"
    case cardSetYear = "card.setYear"
    case cardSetPlace = "card.setPlace"
    case cardSetEvery = "card.setEvery"
    case cardSetTunedBefore = "card.setTunedBefore"
    case cardSetNext = "card.setNext"
    case serviceOpen = "service.open"
    case serviceTune = "service.tune"
    case serviceOpenClient = "service.openClient"
    case serviceSetNote = "service.setNote"
    case serviceSetTuned = "service.setTuned"
    case inspectionPick = "inspection.pick"
    case inspectionOpen = "inspection.open"
    case inspectionRestFine = "inspection.restFine"
    case partSetHow = "part.setHow"
    case partSetNote = "part.setNote"
    case photoTake = "photo.take"
    case photoChoose = "photo.choose"
    case photoOpen = "photo.open"
    case photoSetNote = "photo.setNote"
    case photoSetPart = "photo.setPart"
    case photoAskDelete = "photo.askDelete"
    case photoKeep = "photo.keep"
    case photoDelete = "photo.delete"
    case invoiceOfVisit = "invoice.ofVisit"
    case invoiceOfClient = "invoice.ofClient"
    case invoiceOfNobody = "invoice.ofNobody"
    case invoiceOpen = "invoice.open"
    case invoiceCopy = "invoice.copy"
    case invoiceAdd = "invoice.add"
    case invoiceAddOwn = "invoice.addOwn"
    case invoiceAddOff = "invoice.addOff"
    case invoiceOpenLine = "invoice.openLine"
    case invoiceShare = "invoice.share"
    case invoiceTurnPage = "invoice.turnPage"
    case invoiceOpenPayment = "invoice.openPayment"
    case invoiceSetClient = "invoice.setClient"
    case invoiceSetNumber = "invoice.setNumber"
    case invoiceSetOn = "invoice.setOn"
    case invoiceSetDue = "invoice.setDue"
    case invoiceSetNote = "invoice.setNote"
    case invoiceAskDelete = "invoice.askDelete"
    case invoiceAskCancel = "invoice.askCancel"
    case invoiceKeep = "invoice.keep"
    case invoiceDelete = "invoice.delete"
    case invoiceCancel = "invoice.cancel"
    case invoiceRestore = "invoice.restore"
    case invoiceRepeat = "invoice.repeat"
    case payPlanSetKind = "payPlan.setKind"
    case payPlanOpenPart = "payPlan.openPart"
    case payPlanAdd = "payPlan.add"
    case payPartSetKind = "payPart.setKind"
    case payPartSetRate = "payPart.setRate"
    case payPartSetAmount = "payPart.setAmount"
    case payPartSetDue = "payPart.setDue"
    case payPartRemove = "payPart.remove"
    case estimateOfNobody = "estimate.ofNobody"
    case estimateOfClient = "estimate.ofClient"
    case estimateOfVisit = "estimate.ofVisit"
    case estimateOpen = "estimate.open"
    case estimateShare = "estimate.share"
    case estimateAccept = "estimate.accept"
    case estimateDecline = "estimate.decline"
    case estimateReopen = "estimate.reopen"
    case estimateInvoice = "estimate.invoice"
    case estimateSetUntil = "estimate.setUntil"
    case estimateCopy = "estimate.copy"
    case estimatesSetSearch = "estimates.setSearch"
    case repeatNew = "repeat.new"
    case repeatOpen = "repeat.open"
    case repeatMake = "repeat.make"
    case repeatMakeThis = "repeat.makeThis"
    case repeatSkip = "repeat.skip"
    case repeatStop = "repeat.stop"
    case repeatGoOn = "repeat.goOn"
    case repeatSetEvery = "repeat.setEvery"
    case repeatSetNext = "repeat.setNext"
    case repeatSetUntil = "repeat.setUntil"
    case repeatOpenMade = "repeat.openMade"
    case itemsSetSearch = "items.setSearch"
    case lineSetText = "line.setText"
    case lineSetCount = "line.setCount"
    case lineSetEach = "line.setEach"
    case lineSetTaxed = "line.setTaxed"
    case lineSetOffKind = "line.setOffKind"
    case lineSetOffRate = "line.setOffRate"
    case lineSetOffAmount = "line.setOffAmount"
    case lineKeep = "line.keep"
    case lineRemove = "line.remove"
    case nudgeOpen = "nudge.open"
    case nudgeSetLetter = "nudge.setLetter"
    case nudgeSend = "nudge.send"
    case nudgeShare = "nudge.share"
    case payOpen = "pay.open"
    case payOfVisit = "pay.ofVisit"
    case payQuick = "pay.quick"
    case payFor = "pay.for"
    case paySetItem = "pay.setItem"
    case paySetPrice = "pay.setPrice"
    case paySetClient = "pay.setClient"
    case paySetAmount = "pay.setAmount"
    case paySetTip = "pay.setTip"
    case paySetOwnTip = "pay.setOwnTip"
    case paySetHow = "pay.setHow"
    case paySetGiven = "pay.setGiven"
    case paySetOwnGiven = "pay.setOwnGiven"
    case paySetNote = "pay.setNote"
    case paySendLink = "pay.sendLink"
    case payDone = "pay.done"
    case payUndo = "pay.undo"
    case payClose = "pay.close"
    case paymentSetAmount = "payment.setAmount"
    case paymentSetTip = "payment.setTip"
    case paymentSetFee = "payment.setFee"
    case paymentSetHow = "payment.setHow"
    case paymentSetOn = "payment.setOn"
    case paymentSetNote = "payment.setNote"
    case paymentRemove = "payment.remove"
    case refundOpen = "refund.open"
    case refundSetAmount = "refund.setAmount"
    case refundSetHow = "refund.setHow"
    case refundSetNote = "refund.setNote"
    case refundDone = "refund.done"
    case earningsShow = "earnings.show"
    case earningsSetSearch = "earnings.setSearch"
    case earningsPickMonth = "earnings.pickMonth"
    case earningsSetRemind = "earnings.setRemind"
    case reportSetPeriod = "report.setPeriod"
    case reportExport = "report.export"
    case shopSetName = "shop.setName"
    case shopSetAddress = "shop.setAddress"
    case shopPickAddress = "shop.pickAddress"
    case areasToggle = "areas.toggle"
    case shopSetPhone = "shop.setPhone"
    case shopSetEmail = "shop.setEmail"
    case shopSetTaxNumber = "shop.setTaxNumber"
    case shopSetTax = "shop.setTax"
    case shopSetTaxRate = "shop.setTaxRate"
    case shopSetTerms = "shop.setTerms"
    case shopSetHowToPay = "shop.setHowToPay"
    case shopSetCurrency = "shop.setCurrency"
    case shopSetVenmo = "shop.setVenmo"
    case shopSetVenmoBusiness = "shop.setVenmoBusiness"
    case shopTryVenmo = "shop.tryVenmo"
    case shopSetTips = "shop.setTips"
    case shopOpenPrice = "shop.openPrice"
    case shopAddPrice = "shop.addPrice"
    case priceSetName = "price.setName"
    case priceSetAmount = "price.setAmount"
    case priceSetTaxed = "price.setTaxed"
    case priceSetUsual = "price.setUsual"
    case priceRemove = "price.remove"
    case dueOpen = "due.open"
    case dueSetLetter = "due.setLetter"
    case dueSend = "due.send"
    case dueLater = "due.later"
    case dueOpenCard = "due.openCard"
    case dueSetUsual = "due.setUsual"
    case dueSetRemind = "due.setRemind"
    case activityOfClient = "activity.ofClient"
    case tuneStep = "tune.step"
    case tuneToggleLock = "tune.toggleLock"
    case tuneStopFollowing = "tune.stopFollowing"
    case tuneSetWave = "tune.setWave"
    case tuneSkipSweep = "tune.skipSweep"
    case tuneSweepFirst = "tune.sweepFirst"
    case tuneCheck = "tune.check"
    case tunePickKey = "tune.pickKey"
    case tuneSlideKey = "tune.slideKey"
    case tunePlayStrike = "tune.playStrike"
    case tuneBanner = "tune.banner"
    case tuneNextStep = "tune.nextStep"
    case tunePreviousStep = "tune.previousStep"
    case tuneShowGraph = "tune.showGraph"
    case tuneSizeGraph = "tune.sizeGraph"
    case tuneTapGraph = "tune.tapGraph"
    case tuneZoomGraph = "tune.zoomGraph"
    case tuneWholeGraph = "tune.wholeGraph"
    case sweepSetPass = "sweep.setPass"
    case sweepPickKey = "sweep.pickKey"
    case sweepSlideKey = "sweep.slideKey"
    case sweepRestart = "sweep.restart"
    case sweepRedoWeak = "sweep.redoWeak"
    case sweepSkip = "sweep.skip"
    case sweepLockCurve = "sweep.lockCurve"
    case sweepUnlockCurve = "sweep.unlockCurve"
    case checkStep = "check.step"
    case checkPickKey = "check.pickKey"
    case checkSlideKey = "check.slideKey"
    case checkSetInterval = "check.setInterval"
    case checkSetOffBy = "check.setOffBy"
    case checkStrike = "check.strike"
    case checkPlay = "check.play"
    case octaveSetTestKey = "octave.setTestKey"
    case octaveSetTestWidth = "octave.setTestWidth"
    case octaveStrike = "octave.strike"
    case clientSetVisit = "client.setVisit"
    case clientSetView = "client.setView"
    case clientPresent = "client.present"
    case clientStopPresenting = "client.stopPresenting"
    case clientPickKey = "client.pickKey"
    case clientPickPlot = "client.pickPlot"
    case clientPlayAll = "client.playAll"
    case clientStartSelfCheck = "client.startSelfCheck"
    case clientStopSelfCheck = "client.stopSelfCheck"
    case clientSkipKey = "client.skipKey"
    case clientSendSelfCheck = "client.sendSelfCheck"
    case methodsSetCurve = "methods.setCurve"
    case methodsSetShowSweep = "methods.setShowSweep"
    case methodsSetKeyboardFit = "methods.setKeyboardFit"
    case methodsSetStringFit = "methods.setStringFit"
    case methodsReset = "methods.reset"
    case planSetTemperament = "plan.setTemperament"
    case planSetRaise = "plan.setRaise"
    case planSetCap = "plan.setCap"
    case planSetKind = "plan.setKind"
    case planSetOrder = "plan.setOrder"
    case planReset = "plan.reset"
    case stepsGo = "steps.go"
    case settingsSetA4 = "settings.setA4"
    case settingsSetCurve = "settings.setCurve"
    case settingsSetTemperament = "settings.setTemperament"
    case settingsSetTheme = "settings.setTheme"
    case settingsSetLanguage = "settings.setLanguage"
    case settingsSetKeyNames = "settings.setKeyNames"
    case settingsSetTestPiano = "settings.setTestPiano"
    case settingsSetNewDetector = "settings.setNewDetector"
    case settingsSetMobileData = "settings.setMobileData"
    case settingsSetServer = "settings.setServer"
    case settingsSignIn = "settings.signIn"
    case settingsSignOut = "settings.signOut"
    case settingsSync = "settings.sync"
    case testSetKey = "test.setKey"
    case testSetStrings = "test.setStrings"
    case testSetOff = "test.setOff"
    case testSetSpread = "test.setSpread"
    case testStrike = "test.strike"
    case testCloser = "test.closer"
    case testNext = "test.next"
    case testNoise = "test.noise"
    case testStop = "test.stop"
    case recordingSetCondition = "recording.setCondition"
    case recordingNewSession = "recording.newSession"
    case recordingStart = "recording.start"
    case recordingPause = "recording.pause"
    case recordingReady = "recording.ready"
    case recordingDone = "recording.done"
    case recordingSkip = "recording.skip"
    case recordingExport = "recording.export"
}
enum Argument: Codable, Equatable {
    case text(String), number(Double), bool(Bool)
    init(from decoder: Decoder) throws {
        let c = try decoder.singleValueContainer()
        if let v = try? c.decode(Bool.self) { self = .bool(v) } else if let v = try? c.decode(Double.self) { self = .number(v) } else { self = .text(try c.decode(String.self)) }
    }
    func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        switch self { case .text(let v): try c.encode(v); case .number(let v): try c.encode(v); case .bool(let v): try c.encode(v) }
    }
}
/// What a control asks for, with the values the screen wrote down for it.
struct ActionCall: Decodable, Equatable {
    let name: ActionName
    var arguments: [String: Argument]
    init(_ name: ActionName, _ arguments: [String: Argument] = [:]) { self.name = name; self.arguments = arguments }
    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: AnyKey.self)
        name = try c.decode(ActionName.self, forKey: .init("do"))
        arguments = try Dictionary(uniqueKeysWithValues: c.allKeys.filter { $0.stringValue != "do" }.map { ($0.stringValue, try c.decode(Argument.self, forKey: $0)) })
    }
    func with(_ name: String, _ value: Argument) -> ActionCall { var a = self; if a.arguments[name] == nil { a.arguments[name] = value }; return a }
    /// How the core takes it.
    var json: String {
        var all = arguments; all["do"] = .text(name.rawValue)
        return String(decoding: try! JSONEncoder().encode(all), as: UTF8.self)
    }
}

/// A value written in the screen, or one read from live state.
enum Bind<Value: Decodable>: Decodable {
    case value(Value), state(StateKey)
    init(from decoder: Decoder) throws {
        if let c = try? decoder.container(keyedBy: AnyKey.self), c.contains(.init("state")) { self = .state(try c.decode(StateKey.self, forKey: .init("state"))) }
        else { self = .value(try decoder.singleValueContainer().decode(Value.self)) }
    }
}
/// Words: a fixed text of the screen, or live state.
enum Wording: Decodable {
    case named(Named), state(StateKey)
    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: AnyKey.self)
        self = c.contains(.init("state")) ? .state(try c.decode(StateKey.self, forKey: .init("state"))) : .named(try Named(from: decoder))
    }
}
struct Condition: Decodable { let state: StateKey; let not: Bool?
    @MainActor func holds(_ live: LiveState) -> Bool { live.bool(state) != (not ?? false) }
}
enum Options: Decodable {
    struct Fixed: Decodable { let id: String; let title: Named; let detail: Named? }
    case fixed([Fixed]), state(StateKey)
    init(from decoder: Decoder) throws {
        if let c = try? decoder.container(keyedBy: AnyKey.self) { self = .state(try c.decode(StateKey.self, forKey: .init("state"))) }
        else { self = .fixed(try decoder.singleValueContainer().decode([Fixed].self)) }
    }
}
struct AnyKey: CodingKey {
    let stringValue: String; var intValue: Int? { nil }
    init(_ s: String) { stringValue = s }
    init?(stringValue: String) { self.stringValue = stringValue }
    init?(intValue: Int) { nil }
}
private extension KeyedDecodingContainer where Key == AnyKey {
    func state(_ name: String) throws -> StateKey { try nestedContainer(keyedBy: AnyKey.self, forKey: .init(name)).decode(StateKey.self, forKey: .init("state")) }
    func stateIfPresent(_ name: String) throws -> StateKey? { contains(.init(name)) ? try state(name) : nil }
}

/// What every component has.
struct NodeBase: Decodable { let id: String; let visible: Condition?; let grow: Double?; let yields: Int? }

/// Children side by side.
struct RowNode: Decodable {
    let base: NodeBase
    let gap: Space
    let align: RowAlign
    let wrap: Bind<Bool>
    let children: [ScreenNode]
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        gap = try c.decodeIfPresent(Space.self, forKey: .init("gap")) ?? .s
        align = try c.decodeIfPresent(RowAlign.self, forKey: .init("align")) ?? .center
        wrap = try c.decodeIfPresent(Bind<Bool>.self, forKey: .init("wrap")) ?? .value(false)
        children = try c.decode([ScreenNode].self, forKey: .init("children"))
    }
}
/// Two parts: side by side where the window is wide or short, one above the other where it is narrow.
struct SplitNode: Decodable {
    let base: NodeBase
    let share: Bind<Double>
    let first: [ScreenNode]
    let second: [ScreenNode]
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        share = try c.decodeIfPresent(Bind<Double>.self, forKey: .init("share")) ?? .value(0.5)
        first = try c.decode([ScreenNode].self, forKey: .init("first"))
        second = try c.decode([ScreenNode].self, forKey: .init("second"))
    }
}
/// A surface with an optional heading.
struct PanelNode: Decodable {
    let base: NodeBase
    let title: Wording?
    let detail: Wording?
    let children: [ScreenNode]
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decodeIfPresent(Wording.self, forKey: .init("title"))
        detail = try c.decodeIfPresent(Wording.self, forKey: .init("detail"))
        children = try c.decode([ScreenNode].self, forKey: .init("children"))
    }
}
/// A group in a form or settings page, drawn as the platform's own grouped list.
struct SectionNode: Decodable {
    let base: NodeBase
    let title: Wording?
    let footer: Wording?
    let children: [ScreenNode]
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decodeIfPresent(Wording.self, forKey: .init("title"))
        footer = try c.decodeIfPresent(Wording.self, forKey: .init("footer"))
        children = try c.decode([ScreenNode].self, forKey: .init("children"))
    }
}
/// Words.
struct TextNode: Decodable {
    let base: NodeBase
    let text: Wording
    let style: TextStyle
    let tone: Bind<Tone>
    let align: TextAlign
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        text = try c.decode(Wording.self, forKey: .init("text"))
        style = try c.decodeIfPresent(TextStyle.self, forKey: .init("style")) ?? .body
        tone = try c.decodeIfPresent(Bind<Tone>.self, forKey: .init("tone")) ?? .value(.plain)
        align = try c.decodeIfPresent(TextAlign.self, forKey: .init("align")) ?? .start
    }
}
/// A small label over a value. An empty value is drawn as a light, muted dash: nothing read yet. The one `large` value of a screen stands in the middle, for what the screen is about; its tone colours the detail.
struct StatNode: Decodable {
    let base: NodeBase
    let label: Wording
    let value: Wording
    let detail: Wording?
    let tone: Bind<Tone>
    let large: Bind<Bool>
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        label = try c.decode(Wording.self, forKey: .init("label"))
        value = try c.decode(Wording.self, forKey: .init("value"))
        detail = try c.decodeIfPresent(Wording.self, forKey: .init("detail"))
        tone = try c.decodeIfPresent(Bind<Tone>.self, forKey: .init("tone")) ?? .value(.plain)
        large = try c.decodeIfPresent(Bind<Bool>.self, forKey: .init("large")) ?? .value(false)
    }
}
/// A short word that marks a state.
struct BadgeNode: Decodable {
    let base: NodeBase
    let text: Wording
    let tone: Bind<Tone>
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        text = try c.decode(Wording.self, forKey: .init("text"))
        tone = try c.decodeIfPresent(Bind<Tone>.self, forKey: .init("tone")) ?? .value(.plain)
    }
}
/// Something to know now, with at most one thing to do about it.
struct BannerNode: Decodable {
    let base: NodeBase
    let text: Wording
    let tone: Bind<Tone>
    let button: Wording?
    let action: ActionCall?
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        text = try c.decode(Wording.self, forKey: .init("text"))
        tone = try c.decodeIfPresent(Bind<Tone>.self, forKey: .init("tone")) ?? .value(.accent)
        button = try c.decodeIfPresent(Wording.self, forKey: .init("button"))
        action = try c.decodeIfPresent(ActionCall.self, forKey: .init("action"))
    }
}
/// What a place says when there is nothing in it yet.
struct EmptyNode: Decodable {
    let base: NodeBase
    let icon: Bind<IconName>
    let title: Wording
    let text: Wording?
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        icon = try c.decode(Bind<IconName>.self, forKey: .init("icon"))
        title = try c.decode(Wording.self, forKey: .init("title"))
        text = try c.decodeIfPresent(Wording.self, forKey: .init("text"))
    }
}
/// Does one thing. With `iconOnly` the title is only read aloud; toolbar buttons with an icon always are. A `dot` on an icon says that something waits behind it.
struct ButtonNode: Decodable {
    let base: NodeBase
    let title: Wording
    let icon: Bind<IconName>?
    let role: ButtonRole
    let action: ActionCall
    let enabled: Bind<Bool>
    let active: Bind<Bool>
    let fill: Bind<Bool>
    let iconOnly: Bind<Bool>
    let dot: Bind<Bool>
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decode(Wording.self, forKey: .init("title"))
        icon = try c.decodeIfPresent(Bind<IconName>.self, forKey: .init("icon"))
        role = try c.decodeIfPresent(ButtonRole.self, forKey: .init("role")) ?? .secondary
        action = try c.decode(ActionCall.self, forKey: .init("action"))
        enabled = try c.decodeIfPresent(Bind<Bool>.self, forKey: .init("enabled")) ?? .value(true)
        active = try c.decodeIfPresent(Bind<Bool>.self, forKey: .init("active")) ?? .value(false)
        fill = try c.decodeIfPresent(Bind<Bool>.self, forKey: .init("fill")) ?? .value(false)
        iconOnly = try c.decodeIfPresent(Bind<Bool>.self, forKey: .init("iconOnly")) ?? .value(false)
        dot = try c.decodeIfPresent(Bind<Bool>.self, forKey: .init("dot")) ?? .value(false)
    }
}
/// Pick one. `segmented` for two to five short words, `menu` for more, `list` where each option needs explaining, `tiles` for a few to hit without looking for them, side by side with an amount under each.
struct ChoiceNode: Decodable {
    let base: NodeBase
    let title: Wording?
    let value: StateKey
    let options: Options
    let style: ChoiceStyle
    let action: ActionCall
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decodeIfPresent(Wording.self, forKey: .init("title"))
        value = try c.state("value")
        options = try c.decode(Options.self, forKey: .init("options"))
        style = try c.decodeIfPresent(ChoiceStyle.self, forKey: .init("style")) ?? .menu
        action = try c.decode(ActionCall.self, forKey: .init("action"))
    }
}
/// On or off.
struct ToggleNode: Decodable {
    let base: NodeBase
    let title: Wording
    let detail: Wording?
    let value: StateKey
    let action: ActionCall
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decode(Wording.self, forKey: .init("title"))
        detail = try c.decodeIfPresent(Wording.self, forKey: .init("detail"))
        value = try c.state("value")
        action = try c.decode(ActionCall.self, forKey: .init("action"))
    }
}
/// A number by feel.
struct SliderNode: Decodable {
    let base: NodeBase
    let title: Wording
    let value: StateKey
    let shown: Wording
    let min: Bind<Double>
    let max: Bind<Double>
    let step: Bind<Double>
    let action: ActionCall
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decode(Wording.self, forKey: .init("title"))
        value = try c.state("value")
        shown = try c.decode(Wording.self, forKey: .init("shown"))
        min = try c.decode(Bind<Double>.self, forKey: .init("min"))
        max = try c.decode(Bind<Double>.self, forKey: .init("max"))
        step = try c.decode(Bind<Double>.self, forKey: .init("step"))
        action = try c.decode(ActionCall.self, forKey: .init("action"))
    }
}
/// A number by typing.
struct NumberFieldNode: Decodable {
    let base: NodeBase
    let title: Wording
    let value: StateKey
    let unit: Wording?
    let min: Bind<Double>
    let max: Bind<Double>
    let step: Bind<Double>
    let action: ActionCall
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decode(Wording.self, forKey: .init("title"))
        value = try c.state("value")
        unit = try c.decodeIfPresent(Wording.self, forKey: .init("unit"))
        min = try c.decode(Bind<Double>.self, forKey: .init("min"))
        max = try c.decode(Bind<Double>.self, forKey: .init("max"))
        step = try c.decode(Bind<Double>.self, forKey: .init("step"))
        action = try c.decode(ActionCall.self, forKey: .init("action"))
    }
}
/// A line of words. `long` ones have room for several lines and grow with what is typed. `kind` says what is typed, for the keyboard and for what the device can fill in; `search` narrows what is listed below it. While something is typed in it, `rows` stand right under it, for what it may become; tapping one does `pick` with that row and is done typing.
struct TextFieldNode: Decodable {
    let base: NodeBase
    let title: Wording
    let placeholder: Wording?
    let value: StateKey
    let long: Bind<Bool>
    let kind: TextFieldKind
    let action: ActionCall
    let rows: StateKey?
    let pick: ActionCall?
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decode(Wording.self, forKey: .init("title"))
        placeholder = try c.decodeIfPresent(Wording.self, forKey: .init("placeholder"))
        value = try c.state("value")
        long = try c.decodeIfPresent(Bind<Bool>.self, forKey: .init("long")) ?? .value(false)
        kind = try c.decodeIfPresent(TextFieldKind.self, forKey: .init("kind")) ?? .plain
        action = try c.decode(ActionCall.self, forKey: .init("action"))
        rows = try c.stateIfPresent("rows")
        pick = try c.decodeIfPresent(ActionCall.self, forKey: .init("pick"))
    }
}
/// A day, picked from the platform's own calendar. The value is written 2026-12-27, or is empty for none; `action` gets it the same way.
struct DateFieldNode: Decodable {
    let base: NodeBase
    let title: Wording
    let value: StateKey
    let empty: Wording
    let action: ActionCall
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decode(Wording.self, forKey: .init("title"))
        value = try c.state("value")
        empty = try c.decode(Wording.self, forKey: .init("empty"))
        action = try c.decode(ActionCall.self, forKey: .init("action"))
    }
}
/// A row that opens another screen.
struct LinkNode: Decodable {
    let base: NodeBase
    let title: Wording
    let detail: Wording?
    let icon: Bind<IconName>?
    let opens: ScreenId
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        title = try c.decode(Wording.self, forKey: .init("title"))
        detail = try c.decodeIfPresent(Wording.self, forKey: .init("detail"))
        icon = try c.decodeIfPresent(Bind<IconName>.self, forKey: .init("icon"))
        opens = try c.decode(ScreenId.self, forKey: .init("opens"))
    }
}
/// Rows from live state. Tapping a row does `action` with that row. A row's tone colours its trailing words, or its title when it has none.
struct ListNode: Decodable {
    let base: NodeBase
    let items: StateKey
    let action: ActionCall?
    let empty: Wording?
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        items = try c.state("items")
        action = try c.decodeIfPresent(ActionCall.self, forKey: .init("action"))
        empty = try c.decodeIfPresent(Wording.self, forKey: .init("empty"))
    }
}
/// Rows from live state in groups that open and close. A row that is a `heading` begins a group; it is `selected` while the group is open, and tapping it does `action` with that row. Any other row stands under the heading before it, and its badge is a small heading over it and the rows after it.
struct GroupedListNode: Decodable {
    let base: NodeBase
    let items: StateKey
    let action: ActionCall
    let empty: Wording?
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        items = try c.state("items")
        action = try c.decode(ActionCall.self, forKey: .init("action"))
        empty = try c.decodeIfPresent(Wording.self, forKey: .init("empty"))
    }
}
/// Photos from live state, each a row whose id is the photo's. The app shows the picture it keeps under image/ and that id, with the row's title under it. Tapping one does `action` with that row. With `large` each one takes the whole width, and nothing is under it.
struct PhotosNode: Decodable {
    let base: NodeBase
    let items: StateKey
    let large: Bind<Bool>
    let action: ActionCall?
    let empty: Wording?
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        items = try c.state("items")
        large = try c.decodeIfPresent(Bind<Bool>.self, forKey: .init("large")) ?? .value(false)
        action = try c.decodeIfPresent(ActionCall.self, forKey: .init("action"))
        empty = try c.decodeIfPresent(Wording.self, forKey: .init("empty"))
    }
}
/// What the tuner is doing now, with a ring that fills while it measures.
struct StatusNode: Decodable {
    let base: NodeBase
    let word: StateKey
    let detail: StateKey
    let tone: StateKey
    let progress: StateKey
    let strong: StateKey
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        word = try c.state("word")
        detail = try c.state("detail")
        tone = try c.state("tone")
        progress = try c.state("progress")
        strong = try c.state("strong")
    }
}
/// The big note and how many cents it is off. An empty letter or cents is drawn as a light, muted dash: nothing read yet.
struct ReadingNode: Decodable {
    let base: NodeBase
    let letter: StateKey
    let accidental: StateKey
    let octave: StateKey
    let noteTone: StateKey
    let cents: StateKey
    let centsTone: StateKey
    let detail: StateKey
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        letter = try c.state("letter")
        accidental = try c.state("accidental")
        octave = try c.state("octave")
        noteTone = try c.state("noteTone")
        cents = try c.state("cents")
        centsTone = try c.state("centsTone")
        detail = try c.state("detail")
    }
}
/// Graphs to swipe through, under a row of their names that slides along and can be tapped. As many show at once as the room takes: one on a phone, more on a tablet or a desk. Each has its name, what it says now, and a button to make it larger. When `big`, one graph fills this place, swiping goes on to the next, and every part of the same column that `yields` steps aside. While one is zoomed in (`zoomed` names it), a drag moves the picture instead of turning the page, and a button shows it whole.
struct GraphsNode: Decodable {
    let base: NodeBase
    let value: StateKey
    let big: StateKey
    let zoomed: StateKey
    let show: ActionCall
    let size: ActionCall
    let whole: ActionCall
    let children: [ScreenNode]
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        value = try c.state("value")
        big = try c.state("big")
        zoomed = try c.state("zoomed")
        show = try c.decode(ActionCall.self, forKey: .init("show"))
        size = try c.decode(ActionCall.self, forKey: .init("size"))
        whole = try c.decode(ActionCall.self, forKey: .init("whole"))
        children = try c.decode([ScreenNode].self, forKey: .init("children"))
    }
}
/// One of the `graphs`: a drawing or a list.
struct GraphNode: Decodable {
    let base: NodeBase
    let name: String
    let title: Wording
    let detail: Wording?
    let children: [ScreenNode]
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        name = try c.decode(String.self, forKey: .init("name"))
        title = try c.decode(Wording.self, forKey: .init("title"))
        detail = try c.decodeIfPresent(Wording.self, forKey: .init("detail"))
        children = try c.decode([ScreenNode].self, forKey: .init("children"))
    }
}
/// A picture the core draws, line by line, so it is the same picture in every app. `action` gets where it was tapped (x, y). With `slide`, `action` is done as soon as a finger lands, and `slide` whenever it moves on, also when it has left the picture above or below, with where it is from left to right (x): so something small can be picked with a whole finger. With `zoom`, a pinch or the wheel does that action with how much closer (by), around where (x, y), and how far it was dragged (dx, dy), all as shares of its size; the core draws it again closer up.
struct DrawingNode: Decodable {
    let base: NodeBase
    let name: DrawingName
    let label: Wording
    let height: DrawingHeight
    let action: ActionCall?
    let slide: ActionCall?
    let zoom: ActionCall?
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
        name = try c.decode(DrawingName.self, forKey: .init("name"))
        label = try c.decode(Wording.self, forKey: .init("label"))
        height = try c.decodeIfPresent(DrawingHeight.self, forKey: .init("height")) ?? .medium
        action = try c.decodeIfPresent(ActionCall.self, forKey: .init("action"))
        slide = try c.decodeIfPresent(ActionCall.self, forKey: .init("slide"))
        zoom = try c.decodeIfPresent(ActionCall.self, forKey: .init("zoom"))
    }
}

/// Anything a screen can hold. Draw it with a switch that has no default, so a new component stops the build until it is drawn.
indirect enum ScreenNode: Decodable, Identifiable {
    case row(RowNode)
    case split(SplitNode)
    case panel(PanelNode)
    case section(SectionNode)
    case text(TextNode)
    case stat(StatNode)
    case badge(BadgeNode)
    case banner(BannerNode)
    case empty(EmptyNode)
    case button(ButtonNode)
    case choice(ChoiceNode)
    case toggle(ToggleNode)
    case slider(SliderNode)
    case numberField(NumberFieldNode)
    case textField(TextFieldNode)
    case dateField(DateFieldNode)
    case link(LinkNode)
    case list(ListNode)
    case groupedList(GroupedListNode)
    case photos(PhotosNode)
    case status(StatusNode)
    case reading(ReadingNode)
    case graphs(GraphsNode)
    case graph(GraphNode)
    case drawing(DrawingNode)
    init(from decoder: Decoder) throws {
        let type = try decoder.container(keyedBy: AnyKey.self).decode(String.self, forKey: .init("type"))
        switch type {
        case "row": self = .row(try RowNode(from: decoder))
        case "split": self = .split(try SplitNode(from: decoder))
        case "panel": self = .panel(try PanelNode(from: decoder))
        case "section": self = .section(try SectionNode(from: decoder))
        case "text": self = .text(try TextNode(from: decoder))
        case "stat": self = .stat(try StatNode(from: decoder))
        case "badge": self = .badge(try BadgeNode(from: decoder))
        case "banner": self = .banner(try BannerNode(from: decoder))
        case "empty": self = .empty(try EmptyNode(from: decoder))
        case "button": self = .button(try ButtonNode(from: decoder))
        case "choice": self = .choice(try ChoiceNode(from: decoder))
        case "toggle": self = .toggle(try ToggleNode(from: decoder))
        case "slider": self = .slider(try SliderNode(from: decoder))
        case "numberField": self = .numberField(try NumberFieldNode(from: decoder))
        case "textField": self = .textField(try TextFieldNode(from: decoder))
        case "dateField": self = .dateField(try DateFieldNode(from: decoder))
        case "link": self = .link(try LinkNode(from: decoder))
        case "list": self = .list(try ListNode(from: decoder))
        case "groupedList": self = .groupedList(try GroupedListNode(from: decoder))
        case "photos": self = .photos(try PhotosNode(from: decoder))
        case "status": self = .status(try StatusNode(from: decoder))
        case "reading": self = .reading(try ReadingNode(from: decoder))
        case "graphs": self = .graphs(try GraphsNode(from: decoder))
        case "graph": self = .graph(try GraphNode(from: decoder))
        case "drawing": self = .drawing(try DrawingNode(from: decoder))
        default: throw DecodingError.dataCorrupted(.init(codingPath: decoder.codingPath, debugDescription: "no component \(type)"))
        }
    }
    var base: NodeBase {
        switch self {
        case .row(let n): n.base
        case .split(let n): n.base
        case .panel(let n): n.base
        case .section(let n): n.base
        case .text(let n): n.base
        case .stat(let n): n.base
        case .badge(let n): n.base
        case .banner(let n): n.base
        case .empty(let n): n.base
        case .button(let n): n.base
        case .choice(let n): n.base
        case .toggle(let n): n.base
        case .slider(let n): n.base
        case .numberField(let n): n.base
        case .textField(let n): n.base
        case .dateField(let n): n.base
        case .link(let n): n.base
        case .list(let n): n.base
        case .groupedList(let n): n.base
        case .photos(let n): n.base
        case .status(let n): n.base
        case .reading(let n): n.base
        case .graphs(let n): n.base
        case .graph(let n): n.base
        case .drawing(let n): n.base
        }
    }
    nonisolated var id: String { base.id }
}

enum ScreenLayout: String, Decodable { case fixed, scroll, form }
enum ScreenOpening: String, Decodable { case tab, page, sheet, halfSheet }
struct Screen: Decodable, Identifiable {
    let id: ScreenId
    let title: Wording
    let subtitle: Wording?
    let titleOpens: ScreenId?
    let layout: ScreenLayout
    let live: Bool
    let opensAs: ScreenOpening
    let toolbar: [ScreenNode]
    let bar: [ScreenNode]
    /// Stays in sight while the body scrolls under it.
    let top: [ScreenNode]
    let body: [ScreenNode]
}
struct AppTab: Decodable, Identifiable { let screen: ScreenId; let title: Named; let icon: IconName; var id: String { screen.rawValue } }
/// A part of the app with tabs of its own, and the button that leads out of it again.
struct AppArea: Decodable, Identifiable { let id: String; let leave: ScreenNode?; let tabs: [AppTab] }
struct AppMap: Decodable {
    let start: ScreenId
    let areas: [AppArea]
    func area(of tab: ScreenId) -> AppArea { areas.first { $0.tabs.contains { $0.screen == tab } }! }
}
/// Every screen, as the app came with them or with newer ones in place of some.
struct Pack: Decodable {
    let app: AppMap
    private(set) var screens: [Screen]
    func screen(_ id: ScreenId) -> Screen { screens.first { $0.id == id }! }
    /// Takes the screens the core sends, a JSON list, in place of its own. Strict: anything this app doesn't know is an error.
    func with(_ newer: String) throws -> Pack {
        let newer = try JSONDecoder().decode([Screen].self, from: Data(newer.utf8))
        var all = self
        all.screens = screens.map { own in newer.first { $0.id == own.id } ?? own }
        return all
    }
}
