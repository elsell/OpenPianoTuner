// Generated from design/. Change it there, then run `npm run generate`.

@file:Suppress("EnumEntryName", "unused")
package org.opentuner.app.generated

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.double
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

interface Word { val word: String }
enum class Tone(override val word: String) : Word { Plain("plain"), Secondary("secondary"), Muted("muted"), Accent("accent"), Good("good"), Near("near"), Off("off") }
enum class Space(override val word: String) : Word { None("none"), Xs("xs"), S("s"), M("m"), L("l"), Xl("xl") }
enum class IconName(override val word: String) : Word { Home("home"), Sweep("sweep"), Tune("tune"), Check("check"), Octave("octave"), Client("client"), Settings("settings"), Piano("piano"), Previous("previous"), Next("next"), Skip("skip"), Mic("mic"), Recording("recording"), Lock("lock"), Unlock("unlock"), Play("play"), Stop("stop"), Add("add"), Share("share"), More("more"), Restart("restart"), Close("close"), Down("down"), CheckMark("check_mark"), Warning("warning"), Info("info"), Methods("methods"), Plan("plan"), Move("move"), History("history"), Test("test"), SelfCheck("selfCheck"), Present("present"), Larger("larger"), Smaller("smaller"), Whole("whole"), Gift("gift"), Account("account"), People("people"), Person("person"), Calendar("calendar"), Activity("activity"), Note("note"), Edit("edit"), Money("money"), Invoice("invoice"), Estimate("estimate"), Repeat("repeat"), Copy("copy"), Undo("undo"), Remind("remind"), Report("report"), Price("price"), Discount("discount"), PayPlan("payPlan"), Wallet("wallet"), Shop("shop"), Preview("preview"), Open("open"), Camera("camera"), Photo("photo") }
enum class ScreenId(override val word: String) : Word { Account("account"), Activity("activity"), AddressLists("addressLists"), Advanced("advanced"), Card("card"), Check("check"), Checks("checks"), Client("client"), ClientEdit("clientEdit"), ClientInfo("clientInfo"), Clients("clients"), Due("due"), Earnings("earnings"), Estimate("estimate"), Estimates("estimates"), Inspection("inspection"), Invoice("invoice"), InvoiceAdd("invoiceAdd"), InvoiceLine("invoiceLine"), InvoicePage("invoicePage"), LastTuning("lastTuning"), Methods("methods"), MoveStrikes("moveStrikes"), NewPiano("newPiano"), NewPianos("newPianos"), News("news"), Nudge("nudge"), Octave("octave"), Part("part"), PastWork("pastWork"), Pay("pay"), PayPart("payPart"), PayPlan("payPlan"), Paying("paying"), Payment("payment"), Photo("photo"), Piano("piano"), PianoSettings("pianoSettings"), Pianos("pianos"), PitchRaise("pitchRaise"), Plan("plan"), Price("price"), Prices("prices"), Recording("recording"), Refund("refund"), Reminder("reminder"), Repeat("repeat"), Repeats("repeats"), Report("report"), SelfCheck("selfCheck"), Settings("settings"), Shop("shop"), Steps("steps"), Stiffness("stiffness"), Sweep("sweep"), Temperament("temperament"), TestPiano("testPiano"), Today("today"), Tune("tune"), Visit("visit") }
enum class DrawingName(override val word: String) : Word { Meter("meter"), Trace("trace"), BeatWave("beatWave"), TraceBig("traceBig"), BeatWaveBig("beatWaveBig"), Stiffness("stiffness"), Keyboard("keyboard"), TuneCurve("tuneCurve"), TimeChart("timeChart"), SweepKeyboard("sweepKeyboard"), Inharmonicity("inharmonicity"), SweepCurve("sweepCurve"), CheckWave("checkWave"), CheckGauge("checkGauge"), CheckChart("checkChart"), OctaveScale("octaveScale"), OctaveWave("octaveWave"), OctaveKeys("octaveKeys"), ClientPlot("clientPlot"), ClientKeyboard("clientKeyboard"), MethodCurves("methodCurves"), TemperamentCurves("temperamentCurves"), RaiseCurves("raiseCurves"), LastTuning("lastTuning"), Level("level"), Waveform("waveform"), Filtered("filtered"), Spectrum("spectrum"), Spectrogram("spectrogram"), Partials("partials"), Onsets("onsets"), SelfCheckKeyboard("selfCheckKeyboard"), PianoParts("pianoParts"), Earnings("earnings"), InvoicePage("invoicePage"), PayCode("payCode") }
enum class RowAlign(override val word: String) : Word { Center("center"), Top("top"), Baseline("baseline") }
enum class TextStyle(override val word: String) : Word { Title("title"), Headline("headline"), Body("body"), Detail("detail"), Label("label") }
enum class TextAlign(override val word: String) : Word { Start("start"), Center("center") }
enum class ButtonRole(override val word: String) : Word { Primary("primary"), Secondary("secondary"), Quiet("quiet"), Destructive("destructive") }
enum class ChoiceStyle(override val word: String) : Word { Segmented("segmented"), Menu("menu"), List("list"), Tiles("tiles") }
enum class TextFieldKind(override val word: String) : Word { Plain("plain"), Name("name"), Phone("phone"), Email("email"), Address("address"), Code("code"), Search("search") }
enum class DrawingHeight(override val word: String) : Word { Strip("strip"), Short("short"), Medium("medium"), Tall("tall"), Fill("fill") }
enum class ScreenLayout(override val word: String) : Word { Fixed("fixed"), Scroll("scroll"), Form("form") }
enum class ScreenOpening(override val word: String) : Word { Tab("tab"), Page("page"), Sheet("sheet"), HalfSheet("halfSheet") }

data class Row(val id: String, val title: String, val detail: String, val trailing: String, val tone: Tone, val badge: String, val selected: Boolean, val heading: Boolean)
data class Option(val id: String, val title: String, val detail: String?)
/** The name of a text. What it says in the person's language comes from the core. */
data class Named(val text: String)
/** The texts the app itself asks for. */
enum class AppText(override val word: String) : Word { Back("app-back"), Close("app-close"), Waiting("app-waiting"), Done("app-done"), Choose("app-choose"), PhotoElsewhere("app-photo-elsewhere"), Clear("app-clear"), Open("app-open"), Folded("app-folded"), Controls("app-controls"), Screens("app-screens"), More("app-more"), Larger("app-larger"), Smaller("app-smaller"), Whole("app-whole"), LargerShort("app-larger-short"), SmallerShort("app-smaller-short"), Graphs("app-graphs"), Page("app-page") }

enum class StateKey(override val word: String) : Word {
    AppMicOn("app.micOn"),
    AppMicTitle("app.micTitle"),
    AppMicIcon("app.micIcon"),
    AppNotice("app.notice"),
    AppHasNotice("app.hasNotice"),
    AppTestPiano("app.testPiano"),
    TodayDate("today.date"),
    TodayIsWorking("today.isWorking"),
    TodayVisit("today.visit"),
    TodayStruck("today.struck"),
    TodayPianos("today.pianos"),
    TodayDue("today.due"),
    TodayUnpaid("today.unpaid"),
    TodayHasUnpaid("today.hasUnpaid"),
    TodayReady("today.ready"),
    TodayHasReady("today.hasReady"),
    TodayLately("today.lately"),
    TodayHasLately("today.hasLately"),
    PianosList("pianos.list"),
    PianosSearch("pianos.search"),
    PianosHasMany("pianos.hasMany"),
    PianoName("piano.name"),
    PianoVisit("piano.visit"),
    PianoList("piano.list"),
    PianoSearch("piano.search"),
    PianoHasMany("piano.hasMany"),
    PianoCanGoOn("piano.canGoOn"),
    PianoNewName("piano.newName"),
    PianoNewPlainLow("piano.newPlainLow"),
    PianoNewPlainLowOptions("piano.newPlainLowOptions"),
    PianoRename("piano.rename"),
    PianoA4("piano.a4"),
    PianoStrings("piano.strings"),
    PianoPlainLow("piano.plainLow"),
    PianoPlainLowOptions("piano.plainLowOptions"),
    PianoVisitInfo("piano.visitInfo"),
    PianoAskNewVisit("piano.askNewVisit"),
    PianoWrongPiano("piano.wrongPiano"),
    PianoHasWrongPiano("piano.hasWrongPiano"),
    PianoMoveIntro("piano.moveIntro"),
    PianoMoveGroups("piano.moveGroups"),
    PianoMoveTo("piano.moveTo"),
    PianoMoveToOptions("piano.moveToOptions"),
    PianoCanMove("piano.canMove"),
    ClientsNone("clients.none"),
    ClientsHas("clients.has"),
    ClientsSearch("clients.search"),
    ClientsList("clients.list"),
    ClientsTitle("clients.title"),
    ClientsWays("clients.ways"),
    ClientsNote("clients.note"),
    ClientsPianos("clients.pianos"),
    ClientsVisits("clients.visits"),
    ClientsInvoices("clients.invoices"),
    ClientsEstimates("clients.estimates"),
    ClientsHasEstimates("clients.hasEstimates"),
    ClientsRepeats("clients.repeats"),
    ClientsHasRepeats("clients.hasRepeats"),
    ClientsFormTitle("clients.formTitle"),
    ClientsIsNew("clients.isNew"),
    ClientsCanAdd("clients.canAdd"),
    ClientsName("clients.name"),
    ClientsPhone("clients.phone"),
    ClientsEmail("clients.email"),
    ClientsAddress("clients.address"),
    ClientsAddressRows("clients.addressRows"),
    ClientsFormNote("clients.formNote"),
    ClientsCanDelete("clients.canDelete"),
    ClientsAskDelete("clients.askDelete"),
    PastAsks("past.asks"),
    PastText("past.text"),
    PastProblem("past.problem"),
    PastHasProblem("past.hasProblem"),
    PastHas("past.has"),
    PastSummary("past.summary"),
    PastMore("past.more"),
    PastHasMore("past.hasMore"),
    PastRows("past.rows"),
    PastTrouble("past.trouble"),
    PastHasTrouble("past.hasTrouble"),
    PastCanAdd("past.canAdd"),
    PastAdd("past.add"),
    PastDone("past.done"),
    PastHasDone("past.hasDone"),
    PastBefore("past.before"),
    PastHasBefore("past.hasBefore"),
    PastAskUndo("past.askUndo"),
    PastUndo("past.undo"),
    CardTitle("card.title"),
    CardSubtitle("card.subtitle"),
    CardDue("card.due"),
    CardStartTitle("card.startTitle"),
    CardVisitTitle("card.visitTitle"),
    CardCanLook("card.canLook"),
    CardClient("card.client"),
    CardClientOptions("card.clientOptions"),
    CardNewClient("card.newClient"),
    CardHasClient("card.hasClient"),
    CardMaker("card.maker"),
    CardSerial("card.serial"),
    CardYear("card.year"),
    CardPlace("card.place"),
    CardEvery("card.every"),
    CardEveryOptions("card.everyOptions"),
    CardTunedBefore("card.tunedBefore"),
    CardNext("card.next"),
    CardHasPhotos("card.hasPhotos"),
    CardPhotos("card.photos"),
    CardVisits("card.visits"),
    ServiceTitle("service.title"),
    ServiceSubtitle("service.subtitle"),
    ServiceSummary("service.summary"),
    ServiceStruck("service.struck"),
    ServiceTuneTitle("service.tuneTitle"),
    ServiceCanTune("service.canTune"),
    ServiceClient("service.client"),
    ServiceHasClient("service.hasClient"),
    ServiceNote("service.note"),
    ServiceTuned("service.tuned"),
    ServicePhotos("service.photos"),
    ServiceInvoiced("service.invoiced"),
    ServiceNotInvoiced("service.notInvoiced"),
    ServiceEstimates("service.estimates"),
    ServiceHasEstimates("service.hasEstimates"),
    ServiceCanPay("service.canPay"),
    ServiceInvoice("service.invoice"),
    InvoiceTitle("invoice.title"),
    InvoiceSubtitle("invoice.subtitle"),
    InvoiceClient("invoice.client"),
    InvoiceClientOptions("invoice.clientOptions"),
    InvoiceNameless("invoice.nameless"),
    InvoiceBig("invoice.big"),
    InvoiceBigTitle("invoice.bigTitle"),
    InvoiceStanding("invoice.standing"),
    InvoiceTone("invoice.tone"),
    InvoiceIsChanged("invoice.isChanged"),
    InvoiceLines("invoice.lines"),
    InvoiceSums("invoice.sums"),
    InvoiceHasSums("invoice.hasSums"),
    InvoicePlan("invoice.plan"),
    InvoiceHasPlan("invoice.hasPlan"),
    InvoiceNoPlan("invoice.noPlan"),
    InvoicePlanDetail("invoice.planDetail"),
    InvoiceCanRepeat("invoice.canRepeat"),
    InvoiceRepeatTitle("invoice.repeatTitle"),
    InvoiceHasPaid("invoice.hasPaid"),
    InvoicePayments("invoice.payments"),
    InvoiceCanEdit("invoice.canEdit"),
    InvoiceCanShare("invoice.canShare"),
    InvoiceShareTitle("invoice.shareTitle"),
    InvoiceCanPay("invoice.canPay"),
    InvoiceCanRemind("invoice.canRemind"),
    InvoicePageTitle("invoice.pageTitle"),
    InvoiceNumber("invoice.number"),
    InvoiceOn("invoice.on"),
    InvoiceDue("invoice.due"),
    InvoiceNote("invoice.note"),
    InvoiceCanDelete("invoice.canDelete"),
    InvoiceCanCancel("invoice.canCancel"),
    InvoiceAskDelete("invoice.askDelete"),
    InvoiceAskCancel("invoice.askCancel"),
    InvoiceIsCancelled("invoice.isCancelled"),
    ItemsTitle("items.title"),
    ItemsSearch("items.search"),
    ItemsHasMany("items.hasMany"),
    ItemsList("items.list"),
    ItemsCanTakeOff("items.canTakeOff"),
    LineTitle("line.title"),
    LineIsItem("line.isItem"),
    LineIsOff("line.isOff"),
    LineText("line.text"),
    LineCount("line.count"),
    LineEach("line.each"),
    LineAmount("line.amount"),
    LineUnit("line.unit"),
    LineStep("line.step"),
    LineHasTax("line.hasTax"),
    LineTaxed("line.taxed"),
    LineOffKind("line.offKind"),
    LineOffPercent("line.offPercent"),
    LineOffFixed("line.offFixed"),
    LineOffRate("line.offRate"),
    LineOffAmount("line.offAmount"),
    LineCanKeep("line.canKeep"),
    PayPlanTotal("payPlan.total"),
    PayPlanKind("payPlan.kind"),
    PayPlanKindOptions("payPlan.kindOptions"),
    PayPlanHasParts("payPlan.hasParts"),
    PayPlanParts("payPlan.parts"),
    PayPlanCanAdd("payPlan.canAdd"),
    PayPlanIsEstimate("payPlan.isEstimate"),
    PayPlanIsOver("payPlan.isOver"),
    PayPartTitle("payPart.title"),
    PayPartComesTo("payPart.comesTo"),
    PayPartIsRest("payPart.isRest"),
    PayPartIsOwn("payPart.isOwn"),
    PayPartKind("payPart.kind"),
    PayPartPercent("payPart.percent"),
    PayPartFixed("payPart.fixed"),
    PayPartRate("payPart.rate"),
    PayPartAmount("payPart.amount"),
    PayPartUnit("payPart.unit"),
    PayPartStep("payPart.step"),
    PayPartDue("payPart.due"),
    EstimatesNone("estimates.none"),
    EstimatesHas("estimates.has"),
    EstimatesSummary("estimates.summary"),
    EstimatesHasMany("estimates.hasMany"),
    EstimatesSearch("estimates.search"),
    EstimatesOpen("estimates.open"),
    EstimatesOver("estimates.over"),
    EstimatesHasOver("estimates.hasOver"),
    EstimateTitle("estimate.title"),
    EstimateTotal("estimate.total"),
    EstimateStanding("estimate.standing"),
    EstimateTone("estimate.tone"),
    EstimateUntil("estimate.until"),
    EstimateIsChanged("estimate.isChanged"),
    EstimateCanEdit("estimate.canEdit"),
    EstimateCanSend("estimate.canSend"),
    EstimateCanSendAgain("estimate.canSendAgain"),
    EstimateCanAccept("estimate.canAccept"),
    EstimateCanAcceptEarly("estimate.canAcceptEarly"),
    EstimateCanDecline("estimate.canDecline"),
    EstimateCanReopen("estimate.canReopen"),
    EstimateCanInvoice("estimate.canInvoice"),
    EstimateIsInvoiced("estimate.isInvoiced"),
    EstimateInvoice("estimate.invoice"),
    EstimateCanDelete("estimate.canDelete"),
    EstimateAskDelete("estimate.askDelete"),
    RepeatsNone("repeats.none"),
    RepeatsHas("repeats.has"),
    RepeatsSummary("repeats.summary"),
    RepeatsList("repeats.list"),
    RepeatsReady("repeats.ready"),
    RepeatsHasReady("repeats.hasReady"),
    RepeatTotal("repeat.total"),
    RepeatStanding("repeat.standing"),
    RepeatTone("repeat.tone"),
    RepeatEvery("repeat.every"),
    RepeatEveryOptions("repeat.everyOptions"),
    RepeatNext("repeat.next"),
    RepeatUntil("repeat.until"),
    RepeatIsReady("repeat.isReady"),
    RepeatCanMakeEarly("repeat.canMakeEarly"),
    RepeatIsStopped("repeat.isStopped"),
    RepeatCanStop("repeat.canStop"),
    RepeatMade("repeat.made"),
    RepeatHasMade("repeat.hasMade"),
    RepeatCanDelete("repeat.canDelete"),
    RepeatAskDelete("repeat.askDelete"),
    NudgeTitle("nudge.title"),
    NudgeSubtitle("nudge.subtitle"),
    NudgeText("nudge.text"),
    NudgeLetter("nudge.letter"),
    NudgeWays("nudge.ways"),
    PaySubtitle("pay.subtitle"),
    PayUnit("pay.unit"),
    PayStep("pay.step"),
    PayTotal("pay.total"),
    PayTotalDetail("pay.totalDetail"),
    PayIsOpen("pay.isOpen"),
    PayIsPart("pay.isPart"),
    PayIsQuick("pay.isQuick"),
    PayItem("pay.item"),
    PayItemOptions("pay.itemOptions"),
    PayHasPrice("pay.hasPrice"),
    PayPrice("pay.price"),
    PayClient("pay.client"),
    PayClientOptions("pay.clientOptions"),
    PayHasOpenInvoices("pay.hasOpenInvoices"),
    PayOpenInvoices("pay.openInvoices"),
    PayAmount("pay.amount"),
    PayRest("pay.rest"),
    PayHasTips("pay.hasTips"),
    PayTip("pay.tip"),
    PayTipOptions("pay.tipOptions"),
    PayHasOwnTip("pay.hasOwnTip"),
    PayOwnTip("pay.ownTip"),
    PayCanPickWay("pay.canPickWay"),
    PayHow("pay.how"),
    PayHowOptions("pay.howOptions"),
    PayHasCash("pay.hasCash"),
    PayGiven("pay.given"),
    PayGivenOptions("pay.givenOptions"),
    PayHasOwnGiven("pay.hasOwnGiven"),
    PayOwnGiven("pay.ownGiven"),
    PayHasChange("pay.hasChange"),
    PayChange("pay.change"),
    PayHasCode("pay.hasCode"),
    PayCodeTitle("pay.codeTitle"),
    PayNeedsVenmo("pay.needsVenmo"),
    PayHasNote("pay.hasNote"),
    PayNote("pay.note"),
    PayCanDone("pay.canDone"),
    PayDoneTitle("pay.doneTitle"),
    PayIsDone("pay.isDone"),
    PayDoneWord("pay.doneWord"),
    PayDoneText("pay.doneText"),
    PaymentTitle("payment.title"),
    PaymentIsIn("payment.isIn"),
    PaymentIsBack("payment.isBack"),
    PaymentAmount("payment.amount"),
    PaymentTip("payment.tip"),
    PaymentFee("payment.fee"),
    PaymentUnit("payment.unit"),
    PaymentStep("payment.step"),
    PaymentHow("payment.how"),
    PaymentHowOptions("payment.howOptions"),
    PaymentOn("payment.on"),
    PaymentNote("payment.note"),
    PaymentCanGiveBack("payment.canGiveBack"),
    RefundAmount("refund.amount"),
    RefundUnit("refund.unit"),
    RefundStep("refund.step"),
    RefundHow("refund.how"),
    RefundHowOptions("refund.howOptions"),
    RefundNote("refund.note"),
    RefundMost("refund.most"),
    RefundCanDone("refund.canDone"),
    RefundDoneTitle("refund.doneTitle"),
    EarningsSummary("earnings.summary"),
    EarningsNone("earnings.none"),
    EarningsHas("earnings.has"),
    EarningsMonth("earnings.month"),
    EarningsYearTitle("earnings.yearTitle"),
    EarningsYear("earnings.year"),
    EarningsOwed("earnings.owed"),
    EarningsOwedDetail("earnings.owedDetail"),
    EarningsOwedTone("earnings.owedTone"),
    EarningsShow("earnings.show"),
    EarningsHasMany("earnings.hasMany"),
    EarningsSearch("earnings.search"),
    EarningsList("earnings.list"),
    EarningsEmpty("earnings.empty"),
    EarningsReady("earnings.ready"),
    EarningsHasReady("earnings.hasReady"),
    EarningsCanRemind("earnings.canRemind"),
    EarningsRemind("earnings.remind"),
    EarningsRefused("earnings.refused"),
    ReportPeriod("report.period"),
    ReportPeriodOptions("report.periodOptions"),
    ReportTaken("report.taken"),
    ReportBefore("report.before"),
    ReportSums("report.sums"),
    ReportWays("report.ways"),
    ReportItems("report.items"),
    ReportInvoiced("report.invoiced"),
    ReportHasItems("report.hasItems"),
    ReportCanExport("report.canExport"),
    ShopName("shop.name"),
    ShopAddress("shop.address"),
    ShopAddressRows("shop.addressRows"),
    ShopPhone("shop.phone"),
    ShopEmail("shop.email"),
    ShopTaxNumber("shop.taxNumber"),
    ShopTax("shop.tax"),
    ShopTaxRate("shop.taxRate"),
    ShopHasTax("shop.hasTax"),
    ShopTerms("shop.terms"),
    ShopTermsOptions("shop.termsOptions"),
    ShopHowToPay("shop.howToPay"),
    ShopPaying("shop.paying"),
    ShopCanVenmo("shop.canVenmo"),
    ShopVenmo("shop.venmo"),
    ShopVenmoWrong("shop.venmoWrong"),
    ShopHasVenmo("shop.hasVenmo"),
    ShopVenmoBusiness("shop.venmoBusiness"),
    ShopTips("shop.tips"),
    ShopTipsOptions("shop.tipsOptions"),
    ShopCurrency("shop.currency"),
    ShopCurrencyOptions("shop.currencyOptions"),
    ShopPrices("shop.prices"),
    ShopPricesDetail("shop.pricesDetail"),
    ShopPriceName("shop.priceName"),
    ShopPriceAmount("shop.priceAmount"),
    ShopPriceUnit("shop.priceUnit"),
    ShopPriceStep("shop.priceStep"),
    ShopPriceTaxed("shop.priceTaxed"),
    ShopPriceUsual("shop.priceUsual"),
    InspectionSummary("inspection.summary"),
    InspectionFinish("inspection.finish"),
    InspectionCanFinish("inspection.canFinish"),
    InspectionHasMeasured("inspection.hasMeasured"),
    InspectionNotMeasured("inspection.notMeasured"),
    InspectionMeasured("inspection.measured"),
    InspectionParts("inspection.parts"),
    PartTitle("part.title"),
    PartSubtitle("part.subtitle"),
    PartHow("part.how"),
    PartHowOptions("part.howOptions"),
    PartAgainst("part.against"),
    PartHasAgainst("part.hasAgainst"),
    PartNote("part.note"),
    PartPhotos("part.photos"),
    PhotoCamera("photo.camera"),
    PhotoTrouble("photo.trouble"),
    PhotoHasTrouble("photo.hasTrouble"),
    PhotoTitle("photo.title"),
    PhotoSubtitle("photo.subtitle"),
    PhotoOne("photo.one"),
    PhotoNote("photo.note"),
    PhotoPart("photo.part"),
    PhotoPartOptions("photo.partOptions"),
    PhotoAskDelete("photo.askDelete"),
    DueSummary("due.summary"),
    DueNone("due.none"),
    DueHas("due.has"),
    DueList("due.list"),
    DueSoon("due.soon"),
    DueCanRemind("due.canRemind"),
    DueRemind("due.remind"),
    DueRefused("due.refused"),
    DueUsual("due.usual"),
    DueUsualOptions("due.usualOptions"),
    DueTitle("due.title"),
    DueSubtitle("due.subtitle"),
    DueText("due.text"),
    DueLetter("due.letter"),
    DueWays("due.ways"),
    DueLaterOptions("due.laterOptions"),
    DueLater("due.later"),
    ActivityTitle("activity.title"),
    ActivityList("activity.list"),
    TuneWord("tune.word"),
    TuneWhy("tune.why"),
    TuneTone("tune.tone"),
    TuneStrong("tune.strong"),
    TuneProgress("tune.progress"),
    TuneLetter("tune.letter"),
    TuneAccidental("tune.accidental"),
    TuneOctave("tune.octave"),
    TuneNoteTone("tune.noteTone"),
    TuneCents("tune.cents"),
    TuneCentsTone("tune.centsTone"),
    TuneCentsDetail("tune.centsDetail"),
    TuneFollowing("tune.following"),
    TuneUnison("tune.unison"),
    TuneUnisonTone("tune.unisonTone"),
    TuneTarget("tune.target"),
    TuneRing("tune.ring"),
    TuneWave("tune.wave"),
    TuneWaveDetail("tune.waveDetail"),
    TuneIsTrace("tune.isTrace"),
    TuneIsBeats("tune.isBeats"),
    TuneLocked("tune.locked"),
    TuneLockTitle("tune.lockTitle"),
    TuneLockIcon("tune.lockIcon"),
    TuneKeysSummary("tune.keysSummary"),
    TuneGraph("tune.graph"),
    TuneGraphBig("tune.graphBig"),
    TuneGraphZoomed("tune.graphZoomed"),
    TuneCurveDetail("tune.curveDetail"),
    TuneKeyDetail("tune.keyDetail"),
    TuneTimeDetail("tune.timeDetail"),
    TuneSpectrumDetail("tune.spectrumDetail"),
    TunePartialsDetail("tune.partialsDetail"),
    TuneStiffnessDetail("tune.stiffnessDetail"),
    TuneSoundDetail("tune.soundDetail"),
    TuneFilteredDetail("tune.filteredDetail"),
    TuneRisesDetail("tune.risesDetail"),
    TuneDecisionsDetail("tune.decisionsDetail"),
    TuneTraceDetail("tune.traceDetail"),
    TuneBeatsDetail("tune.beatsDetail"),
    TuneHistory("tune.history"),
    TuneBanner("tune.banner"),
    TuneBannerButton("tune.bannerButton"),
    TuneBannerTone("tune.bannerTone"),
    TuneHasBanner("tune.hasBanner"),
    TuneNeedsSweep("tune.needsSweep"),
    TuneIsOpen("tune.isOpen"),
    TuneSweepWhy("tune.sweepWhy"),
    TuneSweepButton("tune.sweepButton"),
    TuneCheckTitle("tune.checkTitle"),
    TuneHasCheck("tune.hasCheck"),
    TuneStep("tune.step"),
    TuneHasStep("tune.hasStep"),
    TuneDecisions("tune.decisions"),
    SweepPass("sweep.pass"),
    SweepCount("sweep.count"),
    SweepTime("sweep.time"),
    SweepPerKey("sweep.perKey"),
    SweepKey("sweep.key"),
    SweepKeyState("sweep.keyState"),
    SweepKeyTone("sweep.keyTone"),
    SweepPartials("sweep.partials"),
    SweepStiffness("sweep.stiffness"),
    SweepFit("sweep.fit"),
    SweepTries("sweep.tries"),
    SweepMessage("sweep.message"),
    SweepMessageTone("sweep.messageTone"),
    SweepStiffnessTitle("sweep.stiffnessTitle"),
    SweepCurveTitle("sweep.curveTitle"),
    SweepCurveState("sweep.curveState"),
    SweepCurveTone("sweep.curveTone"),
    SweepLocked("sweep.locked"),
    SweepUnlocked("sweep.unlocked"),
    SweepCanLock("sweep.canLock"),
    SweepHasWeak("sweep.hasWeak"),
    CheckKey("check.key"),
    CheckKeyDetail("check.keyDetail"),
    CheckIntervals("check.intervals"),
    CheckInterval("check.interval"),
    CheckTitle("check.title"),
    CheckExpected("check.expected"),
    CheckHeard("check.heard"),
    CheckHeardTone("check.heardTone"),
    CheckSure("check.sure"),
    CheckVerdict("check.verdict"),
    CheckVerdictTone("check.verdictTone"),
    CheckOffBy("check.offBy"),
    CheckOffByShown("check.offByShown"),
    CheckSaved("check.saved"),
    OctaveName("octave.name"),
    OctaveWidth("octave.width"),
    OctaveWidthTone("octave.widthTone"),
    OctaveWidthDetail("octave.widthDetail"),
    OctaveStage("octave.stage"),
    OctaveStageTone("octave.stageTone"),
    OctaveVerdict("octave.verdict"),
    OctavePairs("octave.pairs"),
    OctaveGuide("octave.guide"),
    OctaveHas("octave.has"),
    OctaveNone("octave.none"),
    OctaveLog("octave.log"),
    OctaveTestKey("octave.testKey"),
    OctaveTestWidth("octave.testWidth"),
    OctaveTestWidthShown("octave.testWidthShown"),
    ClientTitle("client.title"),
    ClientSubtitle("client.subtitle"),
    ClientVisit("client.visit"),
    ClientVisits("client.visits"),
    ClientView("client.view"),
    ClientPresenting("client.presenting"),
    ClientWorking("client.working"),
    ClientAverageTitle("client.averageTitle"),
    ClientAverage("client.average"),
    ClientAverageDetail("client.averageDetail"),
    ClientWithin("client.within"),
    ClientWithinDetail("client.withinDetail"),
    ClientClean("client.clean"),
    ClientCleanDetail("client.cleanDetail"),
    ClientHas("client.has"),
    ClientNone("client.none"),
    ClientPlaying("client.playing"),
    ClientPlayTitle("client.playTitle"),
    ClientPlayIcon("client.playIcon"),
    ClientSelfTitle("client.selfTitle"),
    ClientSelfProgress("client.selfProgress"),
    ClientSelfKey("client.selfKey"),
    ClientSelfWhere("client.selfWhere"),
    ClientSelfMessage("client.selfMessage"),
    ClientSelfTone("client.selfTone"),
    ClientSelfRunning("client.selfRunning"),
    ClientSelfDone("client.selfDone"),
    ClientSelfResults("client.selfResults"),
    ClientSelfCanSend("client.selfCanSend"),
    MethodsCurve("methods.curve"),
    MethodsCurveOptions("methods.curveOptions"),
    MethodsCurveText("methods.curveText"),
    MethodsKeyboardFit("methods.keyboardFit"),
    MethodsKeyboardFitOptions("methods.keyboardFitOptions"),
    MethodsKeyboardFitText("methods.keyboardFitText"),
    MethodsStringFit("methods.stringFit"),
    MethodsStringFitOptions("methods.stringFitOptions"),
    MethodsStringFitText("methods.stringFitText"),
    MethodsShowSweep("methods.showSweep"),
    MethodsHasSweep("methods.hasSweep"),
    MethodsSweepDetail("methods.sweepDetail"),
    MethodsCurveName("methods.curveName"),
    MethodsChanged("methods.changed"),
    PlanTemperament("plan.temperament"),
    PlanTemperamentOptions("plan.temperamentOptions"),
    PlanTemperamentName("plan.temperamentName"),
    PlanTemperamentText("plan.temperamentText"),
    PlanTemperamentGraph("plan.temperamentGraph"),
    PlanTemperamentCents("plan.temperamentCents"),
    PlanRaise("plan.raise"),
    PlanRaiseOptions("plan.raiseOptions"),
    PlanRaiseName("plan.raiseName"),
    PlanRaiseText("plan.raiseText"),
    PlanRaiseGraph("plan.raiseGraph"),
    PlanRaiseOn("plan.raiseOn"),
    PlanCap("plan.cap"),
    PlanKind("plan.kind"),
    PlanRaiseWarning("plan.raiseWarning"),
    PlanHasRaiseWarning("plan.hasRaiseWarning"),
    PlanOrder("plan.order"),
    PlanOrderOptions("plan.orderOptions"),
    PlanOrderText("plan.orderText"),
    PlanChanged("plan.changed"),
    StepsTitle("steps.title"),
    StepsList("steps.list"),
    LastHeadline("last.headline"),
    LastSummary("last.summary"),
    LastHas("last.has"),
    LastNone("last.none"),
    LastMethods("last.methods"),
    SettingsA4("settings.a4"),
    SettingsCurve("settings.curve"),
    SettingsTemperament("settings.temperament"),
    SettingsTemperamentOptions("settings.temperamentOptions"),
    SettingsTheme("settings.theme"),
    SettingsLanguage("settings.language"),
    SettingsLanguageOptions("settings.languageOptions"),
    SettingsHasLanguages("settings.hasLanguages"),
    SettingsKeyNames("settings.keyNames"),
    SettingsKeyNamesOptions("settings.keyNamesOptions"),
    SettingsNewDetector("settings.newDetector"),
    SettingsNewPianos("settings.newPianos"),
    SettingsStorage("settings.storage"),
    SettingsVersion("settings.version"),
    SettingsScreens("settings.screens"),
    SettingsServer("settings.server"),
    SettingsAccountTitle("settings.accountTitle"),
    SettingsAccountText("settings.accountText"),
    SettingsSignedIn("settings.signedIn"),
    SettingsSignedOut("settings.signedOut"),
    SettingsCanSignIn("settings.canSignIn"),
    SettingsCanSync("settings.canSync"),
    SettingsFiles("settings.files"),
    SettingsMobileData("settings.mobileData"),
    SettingsAsksMobileData("settings.asksMobileData"),
    SettingsFilesOnly("settings.filesOnly"),
    TestKey("test.key"),
    TestKeyOptions("test.keyOptions"),
    TestStrings("test.strings"),
    TestOff("test.off"),
    TestOffShown("test.offShown"),
    TestSpread("test.spread"),
    TestSpreadShown("test.spreadShown"),
    RecordingSession("recording.session"),
    RecordingCondition("recording.condition"),
    RecordingParts("recording.parts"),
    RecordingTotal("recording.total"),
    RecordingRunning("recording.running"),
    RecordingIdle("recording.idle"),
    RecordingBig("recording.big"),
    RecordingHow("recording.how"),
    RecordingProgress("recording.progress"),
    RecordingMessage("recording.message"),
    RecordingMessageTone("recording.messageTone"),
    RecordingNeedsReady("recording.needsReady"),
    RecordingNeedsDone("recording.needsDone"),
    NewsUnread("news.unread"),
    NewsList("news.list"),
    AreasList("areas.list"),
}

/** Everything the core can show. One observable for each value, so only what reads it is drawn again. */
@Stable
class LiveState {
    var appMicOn: Boolean by mutableStateOf(false)
    var appMicTitle: String by mutableStateOf("")
    var appMicIcon: IconName by mutableStateOf(IconName.Info)
    var appNotice: String by mutableStateOf("")
    var appHasNotice: Boolean by mutableStateOf(false)
    var appTestPiano: Boolean by mutableStateOf(false)
    var todayDate: String by mutableStateOf("")
    var todayIsWorking: Boolean by mutableStateOf(false)
    var todayVisit: String by mutableStateOf("")
    var todayStruck: String by mutableStateOf("")
    var todayPianos: List<Row> by mutableStateOf(emptyList<Row>())
    var todayDue: List<Row> by mutableStateOf(emptyList<Row>())
    var todayUnpaid: List<Row> by mutableStateOf(emptyList<Row>())
    var todayHasUnpaid: Boolean by mutableStateOf(false)
    var todayReady: List<Row> by mutableStateOf(emptyList<Row>())
    var todayHasReady: Boolean by mutableStateOf(false)
    var todayLately: List<Row> by mutableStateOf(emptyList<Row>())
    var todayHasLately: Boolean by mutableStateOf(false)
    var pianosList: List<Row> by mutableStateOf(emptyList<Row>())
    var pianosSearch: String by mutableStateOf("")
    var pianosHasMany: Boolean by mutableStateOf(false)
    var pianoName: String by mutableStateOf("")
    var pianoVisit: String by mutableStateOf("")
    var pianoList: List<Row> by mutableStateOf(emptyList<Row>())
    var pianoSearch: String by mutableStateOf("")
    var pianoHasMany: Boolean by mutableStateOf(false)
    var pianoCanGoOn: Boolean by mutableStateOf(false)
    var pianoNewName: String by mutableStateOf("")
    var pianoNewPlainLow: String by mutableStateOf("")
    var pianoNewPlainLowOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var pianoRename: String by mutableStateOf("")
    var pianoA4: Double by mutableStateOf(0.0)
    var pianoStrings: String by mutableStateOf("")
    var pianoPlainLow: String by mutableStateOf("")
    var pianoPlainLowOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var pianoVisitInfo: String by mutableStateOf("")
    var pianoAskNewVisit: Boolean by mutableStateOf(false)
    var pianoWrongPiano: String by mutableStateOf("")
    var pianoHasWrongPiano: Boolean by mutableStateOf(false)
    var pianoMoveIntro: String by mutableStateOf("")
    var pianoMoveGroups: List<Row> by mutableStateOf(emptyList<Row>())
    var pianoMoveTo: String by mutableStateOf("")
    var pianoMoveToOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var pianoCanMove: Boolean by mutableStateOf(false)
    var clientsNone: Boolean by mutableStateOf(false)
    var clientsHas: Boolean by mutableStateOf(false)
    var clientsSearch: String by mutableStateOf("")
    var clientsList: List<Row> by mutableStateOf(emptyList<Row>())
    var clientsTitle: String by mutableStateOf("")
    var clientsWays: List<Row> by mutableStateOf(emptyList<Row>())
    var clientsNote: String by mutableStateOf("")
    var clientsPianos: List<Row> by mutableStateOf(emptyList<Row>())
    var clientsVisits: List<Row> by mutableStateOf(emptyList<Row>())
    var clientsInvoices: List<Row> by mutableStateOf(emptyList<Row>())
    var clientsEstimates: List<Row> by mutableStateOf(emptyList<Row>())
    var clientsHasEstimates: Boolean by mutableStateOf(false)
    var clientsRepeats: List<Row> by mutableStateOf(emptyList<Row>())
    var clientsHasRepeats: Boolean by mutableStateOf(false)
    var clientsFormTitle: String by mutableStateOf("")
    var clientsIsNew: Boolean by mutableStateOf(false)
    var clientsCanAdd: Boolean by mutableStateOf(false)
    var clientsName: String by mutableStateOf("")
    var clientsPhone: String by mutableStateOf("")
    var clientsEmail: String by mutableStateOf("")
    var clientsAddress: String by mutableStateOf("")
    var clientsAddressRows: List<Row> by mutableStateOf(emptyList<Row>())
    var clientsFormNote: String by mutableStateOf("")
    var clientsCanDelete: Boolean by mutableStateOf(false)
    var clientsAskDelete: Boolean by mutableStateOf(false)
    var pastAsks: Boolean by mutableStateOf(false)
    var pastText: String by mutableStateOf("")
    var pastProblem: String by mutableStateOf("")
    var pastHasProblem: Boolean by mutableStateOf(false)
    var pastHas: Boolean by mutableStateOf(false)
    var pastSummary: String by mutableStateOf("")
    var pastMore: String by mutableStateOf("")
    var pastHasMore: Boolean by mutableStateOf(false)
    var pastRows: List<Row> by mutableStateOf(emptyList<Row>())
    var pastTrouble: List<Row> by mutableStateOf(emptyList<Row>())
    var pastHasTrouble: Boolean by mutableStateOf(false)
    var pastCanAdd: Boolean by mutableStateOf(false)
    var pastAdd: String by mutableStateOf("")
    var pastDone: String by mutableStateOf("")
    var pastHasDone: Boolean by mutableStateOf(false)
    var pastBefore: List<Row> by mutableStateOf(emptyList<Row>())
    var pastHasBefore: Boolean by mutableStateOf(false)
    var pastAskUndo: Boolean by mutableStateOf(false)
    var pastUndo: String by mutableStateOf("")
    var cardTitle: String by mutableStateOf("")
    var cardSubtitle: String by mutableStateOf("")
    var cardDue: String by mutableStateOf("")
    var cardStartTitle: String by mutableStateOf("")
    var cardVisitTitle: String by mutableStateOf("")
    var cardCanLook: Boolean by mutableStateOf(false)
    var cardClient: String by mutableStateOf("")
    var cardClientOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var cardNewClient: String by mutableStateOf("")
    var cardHasClient: Boolean by mutableStateOf(false)
    var cardMaker: String by mutableStateOf("")
    var cardSerial: String by mutableStateOf("")
    var cardYear: String by mutableStateOf("")
    var cardPlace: String by mutableStateOf("")
    var cardEvery: String by mutableStateOf("")
    var cardEveryOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var cardTunedBefore: String by mutableStateOf("")
    var cardNext: String by mutableStateOf("")
    var cardHasPhotos: Boolean by mutableStateOf(false)
    var cardPhotos: List<Row> by mutableStateOf(emptyList<Row>())
    var cardVisits: List<Row> by mutableStateOf(emptyList<Row>())
    var serviceTitle: String by mutableStateOf("")
    var serviceSubtitle: String by mutableStateOf("")
    var serviceSummary: String by mutableStateOf("")
    var serviceStruck: String by mutableStateOf("")
    var serviceTuneTitle: String by mutableStateOf("")
    var serviceCanTune: Boolean by mutableStateOf(false)
    var serviceClient: String by mutableStateOf("")
    var serviceHasClient: Boolean by mutableStateOf(false)
    var serviceNote: String by mutableStateOf("")
    var serviceTuned: Boolean by mutableStateOf(false)
    var servicePhotos: List<Row> by mutableStateOf(emptyList<Row>())
    var serviceInvoiced: Boolean by mutableStateOf(false)
    var serviceNotInvoiced: Boolean by mutableStateOf(false)
    var serviceEstimates: List<Row> by mutableStateOf(emptyList<Row>())
    var serviceHasEstimates: Boolean by mutableStateOf(false)
    var serviceCanPay: Boolean by mutableStateOf(false)
    var serviceInvoice: List<Row> by mutableStateOf(emptyList<Row>())
    var invoiceTitle: String by mutableStateOf("")
    var invoiceSubtitle: String by mutableStateOf("")
    var invoiceClient: String by mutableStateOf("")
    var invoiceClientOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var invoiceNameless: Boolean by mutableStateOf(false)
    var invoiceBig: String by mutableStateOf("")
    var invoiceBigTitle: String by mutableStateOf("")
    var invoiceStanding: String by mutableStateOf("")
    var invoiceTone: Tone by mutableStateOf(Tone.Plain)
    var invoiceIsChanged: Boolean by mutableStateOf(false)
    var invoiceLines: List<Row> by mutableStateOf(emptyList<Row>())
    var invoiceSums: List<Row> by mutableStateOf(emptyList<Row>())
    var invoiceHasSums: Boolean by mutableStateOf(false)
    var invoicePlan: List<Row> by mutableStateOf(emptyList<Row>())
    var invoiceHasPlan: Boolean by mutableStateOf(false)
    var invoiceNoPlan: Boolean by mutableStateOf(false)
    var invoicePlanDetail: String by mutableStateOf("")
    var invoiceCanRepeat: Boolean by mutableStateOf(false)
    var invoiceRepeatTitle: String by mutableStateOf("")
    var invoiceHasPaid: Boolean by mutableStateOf(false)
    var invoicePayments: List<Row> by mutableStateOf(emptyList<Row>())
    var invoiceCanEdit: Boolean by mutableStateOf(false)
    var invoiceCanShare: Boolean by mutableStateOf(false)
    var invoiceShareTitle: String by mutableStateOf("")
    var invoiceCanPay: Boolean by mutableStateOf(false)
    var invoiceCanRemind: Boolean by mutableStateOf(false)
    var invoicePageTitle: String by mutableStateOf("")
    var invoiceNumber: String by mutableStateOf("")
    var invoiceOn: String by mutableStateOf("")
    var invoiceDue: String by mutableStateOf("")
    var invoiceNote: String by mutableStateOf("")
    var invoiceCanDelete: Boolean by mutableStateOf(false)
    var invoiceCanCancel: Boolean by mutableStateOf(false)
    var invoiceAskDelete: Boolean by mutableStateOf(false)
    var invoiceAskCancel: Boolean by mutableStateOf(false)
    var invoiceIsCancelled: Boolean by mutableStateOf(false)
    var itemsTitle: String by mutableStateOf("")
    var itemsSearch: String by mutableStateOf("")
    var itemsHasMany: Boolean by mutableStateOf(false)
    var itemsList: List<Row> by mutableStateOf(emptyList<Row>())
    var itemsCanTakeOff: Boolean by mutableStateOf(false)
    var lineTitle: String by mutableStateOf("")
    var lineIsItem: Boolean by mutableStateOf(false)
    var lineIsOff: Boolean by mutableStateOf(false)
    var lineText: String by mutableStateOf("")
    var lineCount: Double by mutableStateOf(0.0)
    var lineEach: Double by mutableStateOf(0.0)
    var lineAmount: String by mutableStateOf("")
    var lineUnit: String by mutableStateOf("")
    var lineStep: Double by mutableStateOf(0.0)
    var lineHasTax: Boolean by mutableStateOf(false)
    var lineTaxed: Boolean by mutableStateOf(false)
    var lineOffKind: String by mutableStateOf("")
    var lineOffPercent: Boolean by mutableStateOf(false)
    var lineOffFixed: Boolean by mutableStateOf(false)
    var lineOffRate: Double by mutableStateOf(0.0)
    var lineOffAmount: Double by mutableStateOf(0.0)
    var lineCanKeep: Boolean by mutableStateOf(false)
    var payPlanTotal: String by mutableStateOf("")
    var payPlanKind: String by mutableStateOf("")
    var payPlanKindOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var payPlanHasParts: Boolean by mutableStateOf(false)
    var payPlanParts: List<Row> by mutableStateOf(emptyList<Row>())
    var payPlanCanAdd: Boolean by mutableStateOf(false)
    var payPlanIsEstimate: Boolean by mutableStateOf(false)
    var payPlanIsOver: Boolean by mutableStateOf(false)
    var payPartTitle: String by mutableStateOf("")
    var payPartComesTo: String by mutableStateOf("")
    var payPartIsRest: Boolean by mutableStateOf(false)
    var payPartIsOwn: Boolean by mutableStateOf(false)
    var payPartKind: String by mutableStateOf("")
    var payPartPercent: Boolean by mutableStateOf(false)
    var payPartFixed: Boolean by mutableStateOf(false)
    var payPartRate: Double by mutableStateOf(0.0)
    var payPartAmount: Double by mutableStateOf(0.0)
    var payPartUnit: String by mutableStateOf("")
    var payPartStep: Double by mutableStateOf(0.0)
    var payPartDue: String by mutableStateOf("")
    var estimatesNone: Boolean by mutableStateOf(false)
    var estimatesHas: Boolean by mutableStateOf(false)
    var estimatesSummary: String by mutableStateOf("")
    var estimatesHasMany: Boolean by mutableStateOf(false)
    var estimatesSearch: String by mutableStateOf("")
    var estimatesOpen: List<Row> by mutableStateOf(emptyList<Row>())
    var estimatesOver: List<Row> by mutableStateOf(emptyList<Row>())
    var estimatesHasOver: Boolean by mutableStateOf(false)
    var estimateTitle: String by mutableStateOf("")
    var estimateTotal: String by mutableStateOf("")
    var estimateStanding: String by mutableStateOf("")
    var estimateTone: Tone by mutableStateOf(Tone.Plain)
    var estimateUntil: String by mutableStateOf("")
    var estimateIsChanged: Boolean by mutableStateOf(false)
    var estimateCanEdit: Boolean by mutableStateOf(false)
    var estimateCanSend: Boolean by mutableStateOf(false)
    var estimateCanSendAgain: Boolean by mutableStateOf(false)
    var estimateCanAccept: Boolean by mutableStateOf(false)
    var estimateCanAcceptEarly: Boolean by mutableStateOf(false)
    var estimateCanDecline: Boolean by mutableStateOf(false)
    var estimateCanReopen: Boolean by mutableStateOf(false)
    var estimateCanInvoice: Boolean by mutableStateOf(false)
    var estimateIsInvoiced: Boolean by mutableStateOf(false)
    var estimateInvoice: String by mutableStateOf("")
    var estimateCanDelete: Boolean by mutableStateOf(false)
    var estimateAskDelete: Boolean by mutableStateOf(false)
    var repeatsNone: Boolean by mutableStateOf(false)
    var repeatsHas: Boolean by mutableStateOf(false)
    var repeatsSummary: String by mutableStateOf("")
    var repeatsList: List<Row> by mutableStateOf(emptyList<Row>())
    var repeatsReady: List<Row> by mutableStateOf(emptyList<Row>())
    var repeatsHasReady: Boolean by mutableStateOf(false)
    var repeatTotal: String by mutableStateOf("")
    var repeatStanding: String by mutableStateOf("")
    var repeatTone: Tone by mutableStateOf(Tone.Plain)
    var repeatEvery: String by mutableStateOf("")
    var repeatEveryOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var repeatNext: String by mutableStateOf("")
    var repeatUntil: String by mutableStateOf("")
    var repeatIsReady: Boolean by mutableStateOf(false)
    var repeatCanMakeEarly: Boolean by mutableStateOf(false)
    var repeatIsStopped: Boolean by mutableStateOf(false)
    var repeatCanStop: Boolean by mutableStateOf(false)
    var repeatMade: List<Row> by mutableStateOf(emptyList<Row>())
    var repeatHasMade: Boolean by mutableStateOf(false)
    var repeatCanDelete: Boolean by mutableStateOf(false)
    var repeatAskDelete: Boolean by mutableStateOf(false)
    var nudgeTitle: String by mutableStateOf("")
    var nudgeSubtitle: String by mutableStateOf("")
    var nudgeText: String by mutableStateOf("")
    var nudgeLetter: String by mutableStateOf("")
    var nudgeWays: List<Row> by mutableStateOf(emptyList<Row>())
    var paySubtitle: String by mutableStateOf("")
    var payUnit: String by mutableStateOf("")
    var payStep: Double by mutableStateOf(0.0)
    var payTotal: String by mutableStateOf("")
    var payTotalDetail: String by mutableStateOf("")
    var payIsOpen: Boolean by mutableStateOf(false)
    var payIsPart: Boolean by mutableStateOf(false)
    var payIsQuick: Boolean by mutableStateOf(false)
    var payItem: String by mutableStateOf("")
    var payItemOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var payHasPrice: Boolean by mutableStateOf(false)
    var payPrice: Double by mutableStateOf(0.0)
    var payClient: String by mutableStateOf("")
    var payClientOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var payHasOpenInvoices: Boolean by mutableStateOf(false)
    var payOpenInvoices: List<Row> by mutableStateOf(emptyList<Row>())
    var payAmount: Double by mutableStateOf(0.0)
    var payRest: String by mutableStateOf("")
    var payHasTips: Boolean by mutableStateOf(false)
    var payTip: String by mutableStateOf("")
    var payTipOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var payHasOwnTip: Boolean by mutableStateOf(false)
    var payOwnTip: Double by mutableStateOf(0.0)
    var payCanPickWay: Boolean by mutableStateOf(false)
    var payHow: String by mutableStateOf("")
    var payHowOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var payHasCash: Boolean by mutableStateOf(false)
    var payGiven: String by mutableStateOf("")
    var payGivenOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var payHasOwnGiven: Boolean by mutableStateOf(false)
    var payOwnGiven: Double by mutableStateOf(0.0)
    var payHasChange: Boolean by mutableStateOf(false)
    var payChange: String by mutableStateOf("")
    var payHasCode: Boolean by mutableStateOf(false)
    var payCodeTitle: String by mutableStateOf("")
    var payNeedsVenmo: Boolean by mutableStateOf(false)
    var payHasNote: Boolean by mutableStateOf(false)
    var payNote: String by mutableStateOf("")
    var payCanDone: Boolean by mutableStateOf(false)
    var payDoneTitle: String by mutableStateOf("")
    var payIsDone: Boolean by mutableStateOf(false)
    var payDoneWord: String by mutableStateOf("")
    var payDoneText: String by mutableStateOf("")
    var paymentTitle: String by mutableStateOf("")
    var paymentIsIn: Boolean by mutableStateOf(false)
    var paymentIsBack: Boolean by mutableStateOf(false)
    var paymentAmount: Double by mutableStateOf(0.0)
    var paymentTip: Double by mutableStateOf(0.0)
    var paymentFee: Double by mutableStateOf(0.0)
    var paymentUnit: String by mutableStateOf("")
    var paymentStep: Double by mutableStateOf(0.0)
    var paymentHow: String by mutableStateOf("")
    var paymentHowOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var paymentOn: String by mutableStateOf("")
    var paymentNote: String by mutableStateOf("")
    var paymentCanGiveBack: Boolean by mutableStateOf(false)
    var refundAmount: Double by mutableStateOf(0.0)
    var refundUnit: String by mutableStateOf("")
    var refundStep: Double by mutableStateOf(0.0)
    var refundHow: String by mutableStateOf("")
    var refundHowOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var refundNote: String by mutableStateOf("")
    var refundMost: String by mutableStateOf("")
    var refundCanDone: Boolean by mutableStateOf(false)
    var refundDoneTitle: String by mutableStateOf("")
    var earningsSummary: String by mutableStateOf("")
    var earningsNone: Boolean by mutableStateOf(false)
    var earningsHas: Boolean by mutableStateOf(false)
    var earningsMonth: String by mutableStateOf("")
    var earningsYearTitle: String by mutableStateOf("")
    var earningsYear: String by mutableStateOf("")
    var earningsOwed: String by mutableStateOf("")
    var earningsOwedDetail: String by mutableStateOf("")
    var earningsOwedTone: Tone by mutableStateOf(Tone.Plain)
    var earningsShow: String by mutableStateOf("")
    var earningsHasMany: Boolean by mutableStateOf(false)
    var earningsSearch: String by mutableStateOf("")
    var earningsList: List<Row> by mutableStateOf(emptyList<Row>())
    var earningsEmpty: String by mutableStateOf("")
    var earningsReady: List<Row> by mutableStateOf(emptyList<Row>())
    var earningsHasReady: Boolean by mutableStateOf(false)
    var earningsCanRemind: Boolean by mutableStateOf(false)
    var earningsRemind: Boolean by mutableStateOf(false)
    var earningsRefused: Boolean by mutableStateOf(false)
    var reportPeriod: String by mutableStateOf("")
    var reportPeriodOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var reportTaken: String by mutableStateOf("")
    var reportBefore: String by mutableStateOf("")
    var reportSums: List<Row> by mutableStateOf(emptyList<Row>())
    var reportWays: List<Row> by mutableStateOf(emptyList<Row>())
    var reportItems: List<Row> by mutableStateOf(emptyList<Row>())
    var reportInvoiced: String by mutableStateOf("")
    var reportHasItems: Boolean by mutableStateOf(false)
    var reportCanExport: Boolean by mutableStateOf(false)
    var shopName: String by mutableStateOf("")
    var shopAddress: String by mutableStateOf("")
    var shopAddressRows: List<Row> by mutableStateOf(emptyList<Row>())
    var shopPhone: String by mutableStateOf("")
    var shopEmail: String by mutableStateOf("")
    var shopTaxNumber: String by mutableStateOf("")
    var shopTax: String by mutableStateOf("")
    var shopTaxRate: Double by mutableStateOf(0.0)
    var shopHasTax: Boolean by mutableStateOf(false)
    var shopTerms: String by mutableStateOf("")
    var shopTermsOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var shopHowToPay: String by mutableStateOf("")
    var shopPaying: String by mutableStateOf("")
    var shopCanVenmo: Boolean by mutableStateOf(false)
    var shopVenmo: String by mutableStateOf("")
    var shopVenmoWrong: Boolean by mutableStateOf(false)
    var shopHasVenmo: Boolean by mutableStateOf(false)
    var shopVenmoBusiness: Boolean by mutableStateOf(false)
    var shopTips: String by mutableStateOf("")
    var shopTipsOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var shopCurrency: String by mutableStateOf("")
    var shopCurrencyOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var shopPrices: List<Row> by mutableStateOf(emptyList<Row>())
    var shopPricesDetail: String by mutableStateOf("")
    var shopPriceName: String by mutableStateOf("")
    var shopPriceAmount: Double by mutableStateOf(0.0)
    var shopPriceUnit: String by mutableStateOf("")
    var shopPriceStep: Double by mutableStateOf(0.0)
    var shopPriceTaxed: Boolean by mutableStateOf(false)
    var shopPriceUsual: Boolean by mutableStateOf(false)
    var inspectionSummary: String by mutableStateOf("")
    var inspectionFinish: String by mutableStateOf("")
    var inspectionCanFinish: Boolean by mutableStateOf(false)
    var inspectionHasMeasured: Boolean by mutableStateOf(false)
    var inspectionNotMeasured: Boolean by mutableStateOf(false)
    var inspectionMeasured: List<Row> by mutableStateOf(emptyList<Row>())
    var inspectionParts: List<Row> by mutableStateOf(emptyList<Row>())
    var partTitle: String by mutableStateOf("")
    var partSubtitle: String by mutableStateOf("")
    var partHow: String by mutableStateOf("")
    var partHowOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var partAgainst: String by mutableStateOf("")
    var partHasAgainst: Boolean by mutableStateOf(false)
    var partNote: String by mutableStateOf("")
    var partPhotos: List<Row> by mutableStateOf(emptyList<Row>())
    var photoCamera: Boolean by mutableStateOf(false)
    var photoTrouble: String by mutableStateOf("")
    var photoHasTrouble: Boolean by mutableStateOf(false)
    var photoTitle: String by mutableStateOf("")
    var photoSubtitle: String by mutableStateOf("")
    var photoOne: List<Row> by mutableStateOf(emptyList<Row>())
    var photoNote: String by mutableStateOf("")
    var photoPart: String by mutableStateOf("")
    var photoPartOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var photoAskDelete: Boolean by mutableStateOf(false)
    var dueSummary: String by mutableStateOf("")
    var dueNone: Boolean by mutableStateOf(false)
    var dueHas: Boolean by mutableStateOf(false)
    var dueList: List<Row> by mutableStateOf(emptyList<Row>())
    var dueSoon: List<Row> by mutableStateOf(emptyList<Row>())
    var dueCanRemind: Boolean by mutableStateOf(false)
    var dueRemind: Boolean by mutableStateOf(false)
    var dueRefused: Boolean by mutableStateOf(false)
    var dueUsual: String by mutableStateOf("")
    var dueUsualOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var dueTitle: String by mutableStateOf("")
    var dueSubtitle: String by mutableStateOf("")
    var dueText: String by mutableStateOf("")
    var dueLetter: String by mutableStateOf("")
    var dueWays: List<Row> by mutableStateOf(emptyList<Row>())
    var dueLaterOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var dueLater: String by mutableStateOf("")
    var activityTitle: String by mutableStateOf("")
    var activityList: List<Row> by mutableStateOf(emptyList<Row>())
    var tuneWord: String by mutableStateOf("")
    var tuneWhy: String by mutableStateOf("")
    var tuneTone: Tone by mutableStateOf(Tone.Plain)
    var tuneStrong: Boolean by mutableStateOf(false)
    var tuneProgress: Double by mutableStateOf(0.0)
    var tuneLetter: String by mutableStateOf("")
    var tuneAccidental: String by mutableStateOf("")
    var tuneOctave: String by mutableStateOf("")
    var tuneNoteTone: Tone by mutableStateOf(Tone.Plain)
    var tuneCents: String by mutableStateOf("")
    var tuneCentsTone: Tone by mutableStateOf(Tone.Plain)
    var tuneCentsDetail: String by mutableStateOf("")
    var tuneFollowing: Boolean by mutableStateOf(false)
    var tuneUnison: String by mutableStateOf("")
    var tuneUnisonTone: Tone by mutableStateOf(Tone.Plain)
    var tuneTarget: String by mutableStateOf("")
    var tuneRing: String by mutableStateOf("")
    var tuneWave: String by mutableStateOf("")
    var tuneWaveDetail: String by mutableStateOf("")
    var tuneIsTrace: Boolean by mutableStateOf(false)
    var tuneIsBeats: Boolean by mutableStateOf(false)
    var tuneLocked: Boolean by mutableStateOf(false)
    var tuneLockTitle: String by mutableStateOf("")
    var tuneLockIcon: IconName by mutableStateOf(IconName.Info)
    var tuneKeysSummary: String by mutableStateOf("")
    var tuneGraph: String by mutableStateOf("")
    var tuneGraphBig: Boolean by mutableStateOf(false)
    var tuneGraphZoomed: String by mutableStateOf("")
    var tuneCurveDetail: String by mutableStateOf("")
    var tuneKeyDetail: String by mutableStateOf("")
    var tuneTimeDetail: String by mutableStateOf("")
    var tuneSpectrumDetail: String by mutableStateOf("")
    var tunePartialsDetail: String by mutableStateOf("")
    var tuneStiffnessDetail: String by mutableStateOf("")
    var tuneSoundDetail: String by mutableStateOf("")
    var tuneFilteredDetail: String by mutableStateOf("")
    var tuneRisesDetail: String by mutableStateOf("")
    var tuneDecisionsDetail: String by mutableStateOf("")
    var tuneTraceDetail: String by mutableStateOf("")
    var tuneBeatsDetail: String by mutableStateOf("")
    var tuneHistory: List<Row> by mutableStateOf(emptyList<Row>())
    var tuneBanner: String by mutableStateOf("")
    var tuneBannerButton: String by mutableStateOf("")
    var tuneBannerTone: Tone by mutableStateOf(Tone.Plain)
    var tuneHasBanner: Boolean by mutableStateOf(false)
    var tuneNeedsSweep: Boolean by mutableStateOf(false)
    var tuneIsOpen: Boolean by mutableStateOf(false)
    var tuneSweepWhy: String by mutableStateOf("")
    var tuneSweepButton: String by mutableStateOf("")
    var tuneCheckTitle: String by mutableStateOf("")
    var tuneHasCheck: Boolean by mutableStateOf(false)
    var tuneStep: String by mutableStateOf("")
    var tuneHasStep: Boolean by mutableStateOf(false)
    var tuneDecisions: List<Row> by mutableStateOf(emptyList<Row>())
    var sweepPass: String by mutableStateOf("")
    var sweepCount: String by mutableStateOf("")
    var sweepTime: String by mutableStateOf("")
    var sweepPerKey: String by mutableStateOf("")
    var sweepKey: String by mutableStateOf("")
    var sweepKeyState: String by mutableStateOf("")
    var sweepKeyTone: Tone by mutableStateOf(Tone.Plain)
    var sweepPartials: String by mutableStateOf("")
    var sweepStiffness: String by mutableStateOf("")
    var sweepFit: String by mutableStateOf("")
    var sweepTries: String by mutableStateOf("")
    var sweepMessage: String by mutableStateOf("")
    var sweepMessageTone: Tone by mutableStateOf(Tone.Plain)
    var sweepStiffnessTitle: String by mutableStateOf("")
    var sweepCurveTitle: String by mutableStateOf("")
    var sweepCurveState: String by mutableStateOf("")
    var sweepCurveTone: Tone by mutableStateOf(Tone.Plain)
    var sweepLocked: Boolean by mutableStateOf(false)
    var sweepUnlocked: Boolean by mutableStateOf(false)
    var sweepCanLock: Boolean by mutableStateOf(false)
    var sweepHasWeak: Boolean by mutableStateOf(false)
    var checkKey: String by mutableStateOf("")
    var checkKeyDetail: String by mutableStateOf("")
    var checkIntervals: List<Option> by mutableStateOf(emptyList<Option>())
    var checkInterval: String by mutableStateOf("")
    var checkTitle: String by mutableStateOf("")
    var checkExpected: String by mutableStateOf("")
    var checkHeard: String by mutableStateOf("")
    var checkHeardTone: Tone by mutableStateOf(Tone.Plain)
    var checkSure: String by mutableStateOf("")
    var checkVerdict: String by mutableStateOf("")
    var checkVerdictTone: Tone by mutableStateOf(Tone.Plain)
    var checkOffBy: Double by mutableStateOf(0.0)
    var checkOffByShown: String by mutableStateOf("")
    var checkSaved: List<Row> by mutableStateOf(emptyList<Row>())
    var octaveName: String by mutableStateOf("")
    var octaveWidth: String by mutableStateOf("")
    var octaveWidthTone: Tone by mutableStateOf(Tone.Plain)
    var octaveWidthDetail: String by mutableStateOf("")
    var octaveStage: String by mutableStateOf("")
    var octaveStageTone: Tone by mutableStateOf(Tone.Plain)
    var octaveVerdict: String by mutableStateOf("")
    var octavePairs: List<Row> by mutableStateOf(emptyList<Row>())
    var octaveGuide: List<Row> by mutableStateOf(emptyList<Row>())
    var octaveHas: Boolean by mutableStateOf(false)
    var octaveNone: Boolean by mutableStateOf(false)
    var octaveLog: List<Row> by mutableStateOf(emptyList<Row>())
    var octaveTestKey: String by mutableStateOf("")
    var octaveTestWidth: Double by mutableStateOf(0.0)
    var octaveTestWidthShown: String by mutableStateOf("")
    var clientTitle: String by mutableStateOf("")
    var clientSubtitle: String by mutableStateOf("")
    var clientVisit: String by mutableStateOf("")
    var clientVisits: List<Option> by mutableStateOf(emptyList<Option>())
    var clientView: String by mutableStateOf("")
    var clientPresenting: Boolean by mutableStateOf(false)
    var clientWorking: Boolean by mutableStateOf(false)
    var clientAverageTitle: String by mutableStateOf("")
    var clientAverage: String by mutableStateOf("")
    var clientAverageDetail: String by mutableStateOf("")
    var clientWithin: String by mutableStateOf("")
    var clientWithinDetail: String by mutableStateOf("")
    var clientClean: String by mutableStateOf("")
    var clientCleanDetail: String by mutableStateOf("")
    var clientHas: Boolean by mutableStateOf(false)
    var clientNone: Boolean by mutableStateOf(false)
    var clientPlaying: String by mutableStateOf("")
    var clientPlayTitle: String by mutableStateOf("")
    var clientPlayIcon: IconName by mutableStateOf(IconName.Info)
    var clientSelfTitle: String by mutableStateOf("")
    var clientSelfProgress: String by mutableStateOf("")
    var clientSelfKey: String by mutableStateOf("")
    var clientSelfWhere: String by mutableStateOf("")
    var clientSelfMessage: String by mutableStateOf("")
    var clientSelfTone: Tone by mutableStateOf(Tone.Plain)
    var clientSelfRunning: Boolean by mutableStateOf(false)
    var clientSelfDone: Boolean by mutableStateOf(false)
    var clientSelfResults: List<Row> by mutableStateOf(emptyList<Row>())
    var clientSelfCanSend: Boolean by mutableStateOf(false)
    var methodsCurve: String by mutableStateOf("")
    var methodsCurveOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var methodsCurveText: String by mutableStateOf("")
    var methodsKeyboardFit: String by mutableStateOf("")
    var methodsKeyboardFitOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var methodsKeyboardFitText: String by mutableStateOf("")
    var methodsStringFit: String by mutableStateOf("")
    var methodsStringFitOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var methodsStringFitText: String by mutableStateOf("")
    var methodsShowSweep: Boolean by mutableStateOf(false)
    var methodsHasSweep: Boolean by mutableStateOf(false)
    var methodsSweepDetail: String by mutableStateOf("")
    var methodsCurveName: String by mutableStateOf("")
    var methodsChanged: Boolean by mutableStateOf(false)
    var planTemperament: String by mutableStateOf("")
    var planTemperamentOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var planTemperamentName: String by mutableStateOf("")
    var planTemperamentText: String by mutableStateOf("")
    var planTemperamentGraph: String by mutableStateOf("")
    var planTemperamentCents: String by mutableStateOf("")
    var planRaise: String by mutableStateOf("")
    var planRaiseOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var planRaiseName: String by mutableStateOf("")
    var planRaiseText: String by mutableStateOf("")
    var planRaiseGraph: String by mutableStateOf("")
    var planRaiseOn: Boolean by mutableStateOf(false)
    var planCap: String by mutableStateOf("")
    var planKind: String by mutableStateOf("")
    var planRaiseWarning: String by mutableStateOf("")
    var planHasRaiseWarning: Boolean by mutableStateOf(false)
    var planOrder: String by mutableStateOf("")
    var planOrderOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var planOrderText: String by mutableStateOf("")
    var planChanged: Boolean by mutableStateOf(false)
    var stepsTitle: String by mutableStateOf("")
    var stepsList: List<Row> by mutableStateOf(emptyList<Row>())
    var lastHeadline: String by mutableStateOf("")
    var lastSummary: String by mutableStateOf("")
    var lastHas: Boolean by mutableStateOf(false)
    var lastNone: Boolean by mutableStateOf(false)
    var lastMethods: List<Row> by mutableStateOf(emptyList<Row>())
    var settingsA4: Double by mutableStateOf(0.0)
    var settingsCurve: String by mutableStateOf("")
    var settingsTemperament: String by mutableStateOf("")
    var settingsTemperamentOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var settingsTheme: String by mutableStateOf("")
    var settingsLanguage: String by mutableStateOf("")
    var settingsLanguageOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var settingsHasLanguages: Boolean by mutableStateOf(false)
    var settingsKeyNames: String by mutableStateOf("")
    var settingsKeyNamesOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var settingsNewDetector: Boolean by mutableStateOf(false)
    var settingsNewPianos: String by mutableStateOf("")
    var settingsStorage: String by mutableStateOf("")
    var settingsVersion: String by mutableStateOf("")
    var settingsScreens: String by mutableStateOf("")
    var settingsServer: String by mutableStateOf("")
    var settingsAccountTitle: String by mutableStateOf("")
    var settingsAccountText: String by mutableStateOf("")
    var settingsSignedIn: Boolean by mutableStateOf(false)
    var settingsSignedOut: Boolean by mutableStateOf(false)
    var settingsCanSignIn: Boolean by mutableStateOf(false)
    var settingsCanSync: Boolean by mutableStateOf(false)
    var settingsFiles: String by mutableStateOf("")
    var settingsMobileData: Boolean by mutableStateOf(false)
    var settingsAsksMobileData: Boolean by mutableStateOf(false)
    var settingsFilesOnly: Boolean by mutableStateOf(false)
    var testKey: String by mutableStateOf("")
    var testKeyOptions: List<Option> by mutableStateOf(emptyList<Option>())
    var testStrings: String by mutableStateOf("")
    var testOff: Double by mutableStateOf(0.0)
    var testOffShown: String by mutableStateOf("")
    var testSpread: Double by mutableStateOf(0.0)
    var testSpreadShown: String by mutableStateOf("")
    var recordingSession: String by mutableStateOf("")
    var recordingCondition: String by mutableStateOf("")
    var recordingParts: List<Row> by mutableStateOf(emptyList<Row>())
    var recordingTotal: String by mutableStateOf("")
    var recordingRunning: Boolean by mutableStateOf(false)
    var recordingIdle: Boolean by mutableStateOf(false)
    var recordingBig: String by mutableStateOf("")
    var recordingHow: String by mutableStateOf("")
    var recordingProgress: String by mutableStateOf("")
    var recordingMessage: String by mutableStateOf("")
    var recordingMessageTone: Tone by mutableStateOf(Tone.Plain)
    var recordingNeedsReady: Boolean by mutableStateOf(false)
    var recordingNeedsDone: Boolean by mutableStateOf(false)
    var newsUnread: Boolean by mutableStateOf(false)
    var newsList: List<Row> by mutableStateOf(emptyList<Row>())
    var areasList: List<Row> by mutableStateOf(emptyList<Row>())

    /** The language everything is worded in, which way it runs, and the texts of screens and apps in it. */
    var language by mutableStateOf("en")
        private set
    /** Whose rules numbers and dates follow, like es-US. */
    var rules by mutableStateOf("en")
        private set
    var rightToLeft by mutableStateOf(false)
        private set
    private var texts by mutableStateOf(emptyMap<String, String>())

    fun speak(json: String) {
        val o = Json.parseToJsonElement(json).jsonObject
        language = o.need("language").text()
        rules = o.need("rules").text()
        rightToLeft = o.need("rightToLeft").bool()
        texts = o.need("texts").jsonObject.mapValues { it.value.text() }
    }
    fun words(named: Named): String = texts[named.text].orEmpty()
    /** One of the app's own, with what goes in the place of `{graph}`. */
    fun words(text: AppText, vararg given: Pair<String, String>): String = given.fold(texts[text.word].orEmpty()) { t, (name, value) -> t.replace("{$name}", value) }

    /** Takes the core's changes: a JSON object holding only the values that differ. */
    fun apply(json: String) {
        for ((k, v) in Json.parseToJsonElement(json).jsonObject) set(k, v)
    }
    private fun set(key: String, v: JsonElement) {
        when (key) {
            "app.micOn" -> appMicOn = v.bool()
            "app.micTitle" -> appMicTitle = v.text()
            "app.micIcon" -> appMicIcon = v.word(IconName.entries)
            "app.notice" -> appNotice = v.text()
            "app.hasNotice" -> appHasNotice = v.bool()
            "app.testPiano" -> appTestPiano = v.bool()
            "today.date" -> todayDate = v.text()
            "today.isWorking" -> todayIsWorking = v.bool()
            "today.visit" -> todayVisit = v.text()
            "today.struck" -> todayStruck = v.text()
            "today.pianos" -> todayPianos = v.jsonArray.map { it.row() }
            "today.due" -> todayDue = v.jsonArray.map { it.row() }
            "today.unpaid" -> todayUnpaid = v.jsonArray.map { it.row() }
            "today.hasUnpaid" -> todayHasUnpaid = v.bool()
            "today.ready" -> todayReady = v.jsonArray.map { it.row() }
            "today.hasReady" -> todayHasReady = v.bool()
            "today.lately" -> todayLately = v.jsonArray.map { it.row() }
            "today.hasLately" -> todayHasLately = v.bool()
            "pianos.list" -> pianosList = v.jsonArray.map { it.row() }
            "pianos.search" -> pianosSearch = v.text()
            "pianos.hasMany" -> pianosHasMany = v.bool()
            "piano.name" -> pianoName = v.text()
            "piano.visit" -> pianoVisit = v.text()
            "piano.list" -> pianoList = v.jsonArray.map { it.row() }
            "piano.search" -> pianoSearch = v.text()
            "piano.hasMany" -> pianoHasMany = v.bool()
            "piano.canGoOn" -> pianoCanGoOn = v.bool()
            "piano.newName" -> pianoNewName = v.text()
            "piano.newPlainLow" -> pianoNewPlainLow = v.text()
            "piano.newPlainLowOptions" -> pianoNewPlainLowOptions = v.jsonArray.map { it.option() }
            "piano.rename" -> pianoRename = v.text()
            "piano.a4" -> pianoA4 = v.number()
            "piano.strings" -> pianoStrings = v.text()
            "piano.plainLow" -> pianoPlainLow = v.text()
            "piano.plainLowOptions" -> pianoPlainLowOptions = v.jsonArray.map { it.option() }
            "piano.visitInfo" -> pianoVisitInfo = v.text()
            "piano.askNewVisit" -> pianoAskNewVisit = v.bool()
            "piano.wrongPiano" -> pianoWrongPiano = v.text()
            "piano.hasWrongPiano" -> pianoHasWrongPiano = v.bool()
            "piano.moveIntro" -> pianoMoveIntro = v.text()
            "piano.moveGroups" -> pianoMoveGroups = v.jsonArray.map { it.row() }
            "piano.moveTo" -> pianoMoveTo = v.text()
            "piano.moveToOptions" -> pianoMoveToOptions = v.jsonArray.map { it.option() }
            "piano.canMove" -> pianoCanMove = v.bool()
            "clients.none" -> clientsNone = v.bool()
            "clients.has" -> clientsHas = v.bool()
            "clients.search" -> clientsSearch = v.text()
            "clients.list" -> clientsList = v.jsonArray.map { it.row() }
            "clients.title" -> clientsTitle = v.text()
            "clients.ways" -> clientsWays = v.jsonArray.map { it.row() }
            "clients.note" -> clientsNote = v.text()
            "clients.pianos" -> clientsPianos = v.jsonArray.map { it.row() }
            "clients.visits" -> clientsVisits = v.jsonArray.map { it.row() }
            "clients.invoices" -> clientsInvoices = v.jsonArray.map { it.row() }
            "clients.estimates" -> clientsEstimates = v.jsonArray.map { it.row() }
            "clients.hasEstimates" -> clientsHasEstimates = v.bool()
            "clients.repeats" -> clientsRepeats = v.jsonArray.map { it.row() }
            "clients.hasRepeats" -> clientsHasRepeats = v.bool()
            "clients.formTitle" -> clientsFormTitle = v.text()
            "clients.isNew" -> clientsIsNew = v.bool()
            "clients.canAdd" -> clientsCanAdd = v.bool()
            "clients.name" -> clientsName = v.text()
            "clients.phone" -> clientsPhone = v.text()
            "clients.email" -> clientsEmail = v.text()
            "clients.address" -> clientsAddress = v.text()
            "clients.addressRows" -> clientsAddressRows = v.jsonArray.map { it.row() }
            "clients.formNote" -> clientsFormNote = v.text()
            "clients.canDelete" -> clientsCanDelete = v.bool()
            "clients.askDelete" -> clientsAskDelete = v.bool()
            "past.asks" -> pastAsks = v.bool()
            "past.text" -> pastText = v.text()
            "past.problem" -> pastProblem = v.text()
            "past.hasProblem" -> pastHasProblem = v.bool()
            "past.has" -> pastHas = v.bool()
            "past.summary" -> pastSummary = v.text()
            "past.more" -> pastMore = v.text()
            "past.hasMore" -> pastHasMore = v.bool()
            "past.rows" -> pastRows = v.jsonArray.map { it.row() }
            "past.trouble" -> pastTrouble = v.jsonArray.map { it.row() }
            "past.hasTrouble" -> pastHasTrouble = v.bool()
            "past.canAdd" -> pastCanAdd = v.bool()
            "past.add" -> pastAdd = v.text()
            "past.done" -> pastDone = v.text()
            "past.hasDone" -> pastHasDone = v.bool()
            "past.before" -> pastBefore = v.jsonArray.map { it.row() }
            "past.hasBefore" -> pastHasBefore = v.bool()
            "past.askUndo" -> pastAskUndo = v.bool()
            "past.undo" -> pastUndo = v.text()
            "card.title" -> cardTitle = v.text()
            "card.subtitle" -> cardSubtitle = v.text()
            "card.due" -> cardDue = v.text()
            "card.startTitle" -> cardStartTitle = v.text()
            "card.visitTitle" -> cardVisitTitle = v.text()
            "card.canLook" -> cardCanLook = v.bool()
            "card.client" -> cardClient = v.text()
            "card.clientOptions" -> cardClientOptions = v.jsonArray.map { it.option() }
            "card.newClient" -> cardNewClient = v.text()
            "card.hasClient" -> cardHasClient = v.bool()
            "card.maker" -> cardMaker = v.text()
            "card.serial" -> cardSerial = v.text()
            "card.year" -> cardYear = v.text()
            "card.place" -> cardPlace = v.text()
            "card.every" -> cardEvery = v.text()
            "card.everyOptions" -> cardEveryOptions = v.jsonArray.map { it.option() }
            "card.tunedBefore" -> cardTunedBefore = v.text()
            "card.next" -> cardNext = v.text()
            "card.hasPhotos" -> cardHasPhotos = v.bool()
            "card.photos" -> cardPhotos = v.jsonArray.map { it.row() }
            "card.visits" -> cardVisits = v.jsonArray.map { it.row() }
            "service.title" -> serviceTitle = v.text()
            "service.subtitle" -> serviceSubtitle = v.text()
            "service.summary" -> serviceSummary = v.text()
            "service.struck" -> serviceStruck = v.text()
            "service.tuneTitle" -> serviceTuneTitle = v.text()
            "service.canTune" -> serviceCanTune = v.bool()
            "service.client" -> serviceClient = v.text()
            "service.hasClient" -> serviceHasClient = v.bool()
            "service.note" -> serviceNote = v.text()
            "service.tuned" -> serviceTuned = v.bool()
            "service.photos" -> servicePhotos = v.jsonArray.map { it.row() }
            "service.invoiced" -> serviceInvoiced = v.bool()
            "service.notInvoiced" -> serviceNotInvoiced = v.bool()
            "service.estimates" -> serviceEstimates = v.jsonArray.map { it.row() }
            "service.hasEstimates" -> serviceHasEstimates = v.bool()
            "service.canPay" -> serviceCanPay = v.bool()
            "service.invoice" -> serviceInvoice = v.jsonArray.map { it.row() }
            "invoice.title" -> invoiceTitle = v.text()
            "invoice.subtitle" -> invoiceSubtitle = v.text()
            "invoice.client" -> invoiceClient = v.text()
            "invoice.clientOptions" -> invoiceClientOptions = v.jsonArray.map { it.option() }
            "invoice.nameless" -> invoiceNameless = v.bool()
            "invoice.big" -> invoiceBig = v.text()
            "invoice.bigTitle" -> invoiceBigTitle = v.text()
            "invoice.standing" -> invoiceStanding = v.text()
            "invoice.tone" -> invoiceTone = v.word(Tone.entries)
            "invoice.isChanged" -> invoiceIsChanged = v.bool()
            "invoice.lines" -> invoiceLines = v.jsonArray.map { it.row() }
            "invoice.sums" -> invoiceSums = v.jsonArray.map { it.row() }
            "invoice.hasSums" -> invoiceHasSums = v.bool()
            "invoice.plan" -> invoicePlan = v.jsonArray.map { it.row() }
            "invoice.hasPlan" -> invoiceHasPlan = v.bool()
            "invoice.noPlan" -> invoiceNoPlan = v.bool()
            "invoice.planDetail" -> invoicePlanDetail = v.text()
            "invoice.canRepeat" -> invoiceCanRepeat = v.bool()
            "invoice.repeatTitle" -> invoiceRepeatTitle = v.text()
            "invoice.hasPaid" -> invoiceHasPaid = v.bool()
            "invoice.payments" -> invoicePayments = v.jsonArray.map { it.row() }
            "invoice.canEdit" -> invoiceCanEdit = v.bool()
            "invoice.canShare" -> invoiceCanShare = v.bool()
            "invoice.shareTitle" -> invoiceShareTitle = v.text()
            "invoice.canPay" -> invoiceCanPay = v.bool()
            "invoice.canRemind" -> invoiceCanRemind = v.bool()
            "invoice.pageTitle" -> invoicePageTitle = v.text()
            "invoice.number" -> invoiceNumber = v.text()
            "invoice.on" -> invoiceOn = v.text()
            "invoice.due" -> invoiceDue = v.text()
            "invoice.note" -> invoiceNote = v.text()
            "invoice.canDelete" -> invoiceCanDelete = v.bool()
            "invoice.canCancel" -> invoiceCanCancel = v.bool()
            "invoice.askDelete" -> invoiceAskDelete = v.bool()
            "invoice.askCancel" -> invoiceAskCancel = v.bool()
            "invoice.isCancelled" -> invoiceIsCancelled = v.bool()
            "items.title" -> itemsTitle = v.text()
            "items.search" -> itemsSearch = v.text()
            "items.hasMany" -> itemsHasMany = v.bool()
            "items.list" -> itemsList = v.jsonArray.map { it.row() }
            "items.canTakeOff" -> itemsCanTakeOff = v.bool()
            "line.title" -> lineTitle = v.text()
            "line.isItem" -> lineIsItem = v.bool()
            "line.isOff" -> lineIsOff = v.bool()
            "line.text" -> lineText = v.text()
            "line.count" -> lineCount = v.number()
            "line.each" -> lineEach = v.number()
            "line.amount" -> lineAmount = v.text()
            "line.unit" -> lineUnit = v.text()
            "line.step" -> lineStep = v.number()
            "line.hasTax" -> lineHasTax = v.bool()
            "line.taxed" -> lineTaxed = v.bool()
            "line.offKind" -> lineOffKind = v.text()
            "line.offPercent" -> lineOffPercent = v.bool()
            "line.offFixed" -> lineOffFixed = v.bool()
            "line.offRate" -> lineOffRate = v.number()
            "line.offAmount" -> lineOffAmount = v.number()
            "line.canKeep" -> lineCanKeep = v.bool()
            "payPlan.total" -> payPlanTotal = v.text()
            "payPlan.kind" -> payPlanKind = v.text()
            "payPlan.kindOptions" -> payPlanKindOptions = v.jsonArray.map { it.option() }
            "payPlan.hasParts" -> payPlanHasParts = v.bool()
            "payPlan.parts" -> payPlanParts = v.jsonArray.map { it.row() }
            "payPlan.canAdd" -> payPlanCanAdd = v.bool()
            "payPlan.isEstimate" -> payPlanIsEstimate = v.bool()
            "payPlan.isOver" -> payPlanIsOver = v.bool()
            "payPart.title" -> payPartTitle = v.text()
            "payPart.comesTo" -> payPartComesTo = v.text()
            "payPart.isRest" -> payPartIsRest = v.bool()
            "payPart.isOwn" -> payPartIsOwn = v.bool()
            "payPart.kind" -> payPartKind = v.text()
            "payPart.percent" -> payPartPercent = v.bool()
            "payPart.fixed" -> payPartFixed = v.bool()
            "payPart.rate" -> payPartRate = v.number()
            "payPart.amount" -> payPartAmount = v.number()
            "payPart.unit" -> payPartUnit = v.text()
            "payPart.step" -> payPartStep = v.number()
            "payPart.due" -> payPartDue = v.text()
            "estimates.none" -> estimatesNone = v.bool()
            "estimates.has" -> estimatesHas = v.bool()
            "estimates.summary" -> estimatesSummary = v.text()
            "estimates.hasMany" -> estimatesHasMany = v.bool()
            "estimates.search" -> estimatesSearch = v.text()
            "estimates.open" -> estimatesOpen = v.jsonArray.map { it.row() }
            "estimates.over" -> estimatesOver = v.jsonArray.map { it.row() }
            "estimates.hasOver" -> estimatesHasOver = v.bool()
            "estimate.title" -> estimateTitle = v.text()
            "estimate.total" -> estimateTotal = v.text()
            "estimate.standing" -> estimateStanding = v.text()
            "estimate.tone" -> estimateTone = v.word(Tone.entries)
            "estimate.until" -> estimateUntil = v.text()
            "estimate.isChanged" -> estimateIsChanged = v.bool()
            "estimate.canEdit" -> estimateCanEdit = v.bool()
            "estimate.canSend" -> estimateCanSend = v.bool()
            "estimate.canSendAgain" -> estimateCanSendAgain = v.bool()
            "estimate.canAccept" -> estimateCanAccept = v.bool()
            "estimate.canAcceptEarly" -> estimateCanAcceptEarly = v.bool()
            "estimate.canDecline" -> estimateCanDecline = v.bool()
            "estimate.canReopen" -> estimateCanReopen = v.bool()
            "estimate.canInvoice" -> estimateCanInvoice = v.bool()
            "estimate.isInvoiced" -> estimateIsInvoiced = v.bool()
            "estimate.invoice" -> estimateInvoice = v.text()
            "estimate.canDelete" -> estimateCanDelete = v.bool()
            "estimate.askDelete" -> estimateAskDelete = v.bool()
            "repeats.none" -> repeatsNone = v.bool()
            "repeats.has" -> repeatsHas = v.bool()
            "repeats.summary" -> repeatsSummary = v.text()
            "repeats.list" -> repeatsList = v.jsonArray.map { it.row() }
            "repeats.ready" -> repeatsReady = v.jsonArray.map { it.row() }
            "repeats.hasReady" -> repeatsHasReady = v.bool()
            "repeat.total" -> repeatTotal = v.text()
            "repeat.standing" -> repeatStanding = v.text()
            "repeat.tone" -> repeatTone = v.word(Tone.entries)
            "repeat.every" -> repeatEvery = v.text()
            "repeat.everyOptions" -> repeatEveryOptions = v.jsonArray.map { it.option() }
            "repeat.next" -> repeatNext = v.text()
            "repeat.until" -> repeatUntil = v.text()
            "repeat.isReady" -> repeatIsReady = v.bool()
            "repeat.canMakeEarly" -> repeatCanMakeEarly = v.bool()
            "repeat.isStopped" -> repeatIsStopped = v.bool()
            "repeat.canStop" -> repeatCanStop = v.bool()
            "repeat.made" -> repeatMade = v.jsonArray.map { it.row() }
            "repeat.hasMade" -> repeatHasMade = v.bool()
            "repeat.canDelete" -> repeatCanDelete = v.bool()
            "repeat.askDelete" -> repeatAskDelete = v.bool()
            "nudge.title" -> nudgeTitle = v.text()
            "nudge.subtitle" -> nudgeSubtitle = v.text()
            "nudge.text" -> nudgeText = v.text()
            "nudge.letter" -> nudgeLetter = v.text()
            "nudge.ways" -> nudgeWays = v.jsonArray.map { it.row() }
            "pay.subtitle" -> paySubtitle = v.text()
            "pay.unit" -> payUnit = v.text()
            "pay.step" -> payStep = v.number()
            "pay.total" -> payTotal = v.text()
            "pay.totalDetail" -> payTotalDetail = v.text()
            "pay.isOpen" -> payIsOpen = v.bool()
            "pay.isPart" -> payIsPart = v.bool()
            "pay.isQuick" -> payIsQuick = v.bool()
            "pay.item" -> payItem = v.text()
            "pay.itemOptions" -> payItemOptions = v.jsonArray.map { it.option() }
            "pay.hasPrice" -> payHasPrice = v.bool()
            "pay.price" -> payPrice = v.number()
            "pay.client" -> payClient = v.text()
            "pay.clientOptions" -> payClientOptions = v.jsonArray.map { it.option() }
            "pay.hasOpenInvoices" -> payHasOpenInvoices = v.bool()
            "pay.openInvoices" -> payOpenInvoices = v.jsonArray.map { it.row() }
            "pay.amount" -> payAmount = v.number()
            "pay.rest" -> payRest = v.text()
            "pay.hasTips" -> payHasTips = v.bool()
            "pay.tip" -> payTip = v.text()
            "pay.tipOptions" -> payTipOptions = v.jsonArray.map { it.option() }
            "pay.hasOwnTip" -> payHasOwnTip = v.bool()
            "pay.ownTip" -> payOwnTip = v.number()
            "pay.canPickWay" -> payCanPickWay = v.bool()
            "pay.how" -> payHow = v.text()
            "pay.howOptions" -> payHowOptions = v.jsonArray.map { it.option() }
            "pay.hasCash" -> payHasCash = v.bool()
            "pay.given" -> payGiven = v.text()
            "pay.givenOptions" -> payGivenOptions = v.jsonArray.map { it.option() }
            "pay.hasOwnGiven" -> payHasOwnGiven = v.bool()
            "pay.ownGiven" -> payOwnGiven = v.number()
            "pay.hasChange" -> payHasChange = v.bool()
            "pay.change" -> payChange = v.text()
            "pay.hasCode" -> payHasCode = v.bool()
            "pay.codeTitle" -> payCodeTitle = v.text()
            "pay.needsVenmo" -> payNeedsVenmo = v.bool()
            "pay.hasNote" -> payHasNote = v.bool()
            "pay.note" -> payNote = v.text()
            "pay.canDone" -> payCanDone = v.bool()
            "pay.doneTitle" -> payDoneTitle = v.text()
            "pay.isDone" -> payIsDone = v.bool()
            "pay.doneWord" -> payDoneWord = v.text()
            "pay.doneText" -> payDoneText = v.text()
            "payment.title" -> paymentTitle = v.text()
            "payment.isIn" -> paymentIsIn = v.bool()
            "payment.isBack" -> paymentIsBack = v.bool()
            "payment.amount" -> paymentAmount = v.number()
            "payment.tip" -> paymentTip = v.number()
            "payment.fee" -> paymentFee = v.number()
            "payment.unit" -> paymentUnit = v.text()
            "payment.step" -> paymentStep = v.number()
            "payment.how" -> paymentHow = v.text()
            "payment.howOptions" -> paymentHowOptions = v.jsonArray.map { it.option() }
            "payment.on" -> paymentOn = v.text()
            "payment.note" -> paymentNote = v.text()
            "payment.canGiveBack" -> paymentCanGiveBack = v.bool()
            "refund.amount" -> refundAmount = v.number()
            "refund.unit" -> refundUnit = v.text()
            "refund.step" -> refundStep = v.number()
            "refund.how" -> refundHow = v.text()
            "refund.howOptions" -> refundHowOptions = v.jsonArray.map { it.option() }
            "refund.note" -> refundNote = v.text()
            "refund.most" -> refundMost = v.text()
            "refund.canDone" -> refundCanDone = v.bool()
            "refund.doneTitle" -> refundDoneTitle = v.text()
            "earnings.summary" -> earningsSummary = v.text()
            "earnings.none" -> earningsNone = v.bool()
            "earnings.has" -> earningsHas = v.bool()
            "earnings.month" -> earningsMonth = v.text()
            "earnings.yearTitle" -> earningsYearTitle = v.text()
            "earnings.year" -> earningsYear = v.text()
            "earnings.owed" -> earningsOwed = v.text()
            "earnings.owedDetail" -> earningsOwedDetail = v.text()
            "earnings.owedTone" -> earningsOwedTone = v.word(Tone.entries)
            "earnings.show" -> earningsShow = v.text()
            "earnings.hasMany" -> earningsHasMany = v.bool()
            "earnings.search" -> earningsSearch = v.text()
            "earnings.list" -> earningsList = v.jsonArray.map { it.row() }
            "earnings.empty" -> earningsEmpty = v.text()
            "earnings.ready" -> earningsReady = v.jsonArray.map { it.row() }
            "earnings.hasReady" -> earningsHasReady = v.bool()
            "earnings.canRemind" -> earningsCanRemind = v.bool()
            "earnings.remind" -> earningsRemind = v.bool()
            "earnings.refused" -> earningsRefused = v.bool()
            "report.period" -> reportPeriod = v.text()
            "report.periodOptions" -> reportPeriodOptions = v.jsonArray.map { it.option() }
            "report.taken" -> reportTaken = v.text()
            "report.before" -> reportBefore = v.text()
            "report.sums" -> reportSums = v.jsonArray.map { it.row() }
            "report.ways" -> reportWays = v.jsonArray.map { it.row() }
            "report.items" -> reportItems = v.jsonArray.map { it.row() }
            "report.invoiced" -> reportInvoiced = v.text()
            "report.hasItems" -> reportHasItems = v.bool()
            "report.canExport" -> reportCanExport = v.bool()
            "shop.name" -> shopName = v.text()
            "shop.address" -> shopAddress = v.text()
            "shop.addressRows" -> shopAddressRows = v.jsonArray.map { it.row() }
            "shop.phone" -> shopPhone = v.text()
            "shop.email" -> shopEmail = v.text()
            "shop.taxNumber" -> shopTaxNumber = v.text()
            "shop.tax" -> shopTax = v.text()
            "shop.taxRate" -> shopTaxRate = v.number()
            "shop.hasTax" -> shopHasTax = v.bool()
            "shop.terms" -> shopTerms = v.text()
            "shop.termsOptions" -> shopTermsOptions = v.jsonArray.map { it.option() }
            "shop.howToPay" -> shopHowToPay = v.text()
            "shop.paying" -> shopPaying = v.text()
            "shop.canVenmo" -> shopCanVenmo = v.bool()
            "shop.venmo" -> shopVenmo = v.text()
            "shop.venmoWrong" -> shopVenmoWrong = v.bool()
            "shop.hasVenmo" -> shopHasVenmo = v.bool()
            "shop.venmoBusiness" -> shopVenmoBusiness = v.bool()
            "shop.tips" -> shopTips = v.text()
            "shop.tipsOptions" -> shopTipsOptions = v.jsonArray.map { it.option() }
            "shop.currency" -> shopCurrency = v.text()
            "shop.currencyOptions" -> shopCurrencyOptions = v.jsonArray.map { it.option() }
            "shop.prices" -> shopPrices = v.jsonArray.map { it.row() }
            "shop.pricesDetail" -> shopPricesDetail = v.text()
            "shop.priceName" -> shopPriceName = v.text()
            "shop.priceAmount" -> shopPriceAmount = v.number()
            "shop.priceUnit" -> shopPriceUnit = v.text()
            "shop.priceStep" -> shopPriceStep = v.number()
            "shop.priceTaxed" -> shopPriceTaxed = v.bool()
            "shop.priceUsual" -> shopPriceUsual = v.bool()
            "inspection.summary" -> inspectionSummary = v.text()
            "inspection.finish" -> inspectionFinish = v.text()
            "inspection.canFinish" -> inspectionCanFinish = v.bool()
            "inspection.hasMeasured" -> inspectionHasMeasured = v.bool()
            "inspection.notMeasured" -> inspectionNotMeasured = v.bool()
            "inspection.measured" -> inspectionMeasured = v.jsonArray.map { it.row() }
            "inspection.parts" -> inspectionParts = v.jsonArray.map { it.row() }
            "part.title" -> partTitle = v.text()
            "part.subtitle" -> partSubtitle = v.text()
            "part.how" -> partHow = v.text()
            "part.howOptions" -> partHowOptions = v.jsonArray.map { it.option() }
            "part.against" -> partAgainst = v.text()
            "part.hasAgainst" -> partHasAgainst = v.bool()
            "part.note" -> partNote = v.text()
            "part.photos" -> partPhotos = v.jsonArray.map { it.row() }
            "photo.camera" -> photoCamera = v.bool()
            "photo.trouble" -> photoTrouble = v.text()
            "photo.hasTrouble" -> photoHasTrouble = v.bool()
            "photo.title" -> photoTitle = v.text()
            "photo.subtitle" -> photoSubtitle = v.text()
            "photo.one" -> photoOne = v.jsonArray.map { it.row() }
            "photo.note" -> photoNote = v.text()
            "photo.part" -> photoPart = v.text()
            "photo.partOptions" -> photoPartOptions = v.jsonArray.map { it.option() }
            "photo.askDelete" -> photoAskDelete = v.bool()
            "due.summary" -> dueSummary = v.text()
            "due.none" -> dueNone = v.bool()
            "due.has" -> dueHas = v.bool()
            "due.list" -> dueList = v.jsonArray.map { it.row() }
            "due.soon" -> dueSoon = v.jsonArray.map { it.row() }
            "due.canRemind" -> dueCanRemind = v.bool()
            "due.remind" -> dueRemind = v.bool()
            "due.refused" -> dueRefused = v.bool()
            "due.usual" -> dueUsual = v.text()
            "due.usualOptions" -> dueUsualOptions = v.jsonArray.map { it.option() }
            "due.title" -> dueTitle = v.text()
            "due.subtitle" -> dueSubtitle = v.text()
            "due.text" -> dueText = v.text()
            "due.letter" -> dueLetter = v.text()
            "due.ways" -> dueWays = v.jsonArray.map { it.row() }
            "due.laterOptions" -> dueLaterOptions = v.jsonArray.map { it.option() }
            "due.later" -> dueLater = v.text()
            "activity.title" -> activityTitle = v.text()
            "activity.list" -> activityList = v.jsonArray.map { it.row() }
            "tune.word" -> tuneWord = v.text()
            "tune.why" -> tuneWhy = v.text()
            "tune.tone" -> tuneTone = v.word(Tone.entries)
            "tune.strong" -> tuneStrong = v.bool()
            "tune.progress" -> tuneProgress = v.number()
            "tune.letter" -> tuneLetter = v.text()
            "tune.accidental" -> tuneAccidental = v.text()
            "tune.octave" -> tuneOctave = v.text()
            "tune.noteTone" -> tuneNoteTone = v.word(Tone.entries)
            "tune.cents" -> tuneCents = v.text()
            "tune.centsTone" -> tuneCentsTone = v.word(Tone.entries)
            "tune.centsDetail" -> tuneCentsDetail = v.text()
            "tune.following" -> tuneFollowing = v.bool()
            "tune.unison" -> tuneUnison = v.text()
            "tune.unisonTone" -> tuneUnisonTone = v.word(Tone.entries)
            "tune.target" -> tuneTarget = v.text()
            "tune.ring" -> tuneRing = v.text()
            "tune.wave" -> tuneWave = v.text()
            "tune.waveDetail" -> tuneWaveDetail = v.text()
            "tune.isTrace" -> tuneIsTrace = v.bool()
            "tune.isBeats" -> tuneIsBeats = v.bool()
            "tune.locked" -> tuneLocked = v.bool()
            "tune.lockTitle" -> tuneLockTitle = v.text()
            "tune.lockIcon" -> tuneLockIcon = v.word(IconName.entries)
            "tune.keysSummary" -> tuneKeysSummary = v.text()
            "tune.graph" -> tuneGraph = v.text()
            "tune.graphBig" -> tuneGraphBig = v.bool()
            "tune.graphZoomed" -> tuneGraphZoomed = v.text()
            "tune.curveDetail" -> tuneCurveDetail = v.text()
            "tune.keyDetail" -> tuneKeyDetail = v.text()
            "tune.timeDetail" -> tuneTimeDetail = v.text()
            "tune.spectrumDetail" -> tuneSpectrumDetail = v.text()
            "tune.partialsDetail" -> tunePartialsDetail = v.text()
            "tune.stiffnessDetail" -> tuneStiffnessDetail = v.text()
            "tune.soundDetail" -> tuneSoundDetail = v.text()
            "tune.filteredDetail" -> tuneFilteredDetail = v.text()
            "tune.risesDetail" -> tuneRisesDetail = v.text()
            "tune.decisionsDetail" -> tuneDecisionsDetail = v.text()
            "tune.traceDetail" -> tuneTraceDetail = v.text()
            "tune.beatsDetail" -> tuneBeatsDetail = v.text()
            "tune.history" -> tuneHistory = v.jsonArray.map { it.row() }
            "tune.banner" -> tuneBanner = v.text()
            "tune.bannerButton" -> tuneBannerButton = v.text()
            "tune.bannerTone" -> tuneBannerTone = v.word(Tone.entries)
            "tune.hasBanner" -> tuneHasBanner = v.bool()
            "tune.needsSweep" -> tuneNeedsSweep = v.bool()
            "tune.isOpen" -> tuneIsOpen = v.bool()
            "tune.sweepWhy" -> tuneSweepWhy = v.text()
            "tune.sweepButton" -> tuneSweepButton = v.text()
            "tune.checkTitle" -> tuneCheckTitle = v.text()
            "tune.hasCheck" -> tuneHasCheck = v.bool()
            "tune.step" -> tuneStep = v.text()
            "tune.hasStep" -> tuneHasStep = v.bool()
            "tune.decisions" -> tuneDecisions = v.jsonArray.map { it.row() }
            "sweep.pass" -> sweepPass = v.text()
            "sweep.count" -> sweepCount = v.text()
            "sweep.time" -> sweepTime = v.text()
            "sweep.perKey" -> sweepPerKey = v.text()
            "sweep.key" -> sweepKey = v.text()
            "sweep.keyState" -> sweepKeyState = v.text()
            "sweep.keyTone" -> sweepKeyTone = v.word(Tone.entries)
            "sweep.partials" -> sweepPartials = v.text()
            "sweep.stiffness" -> sweepStiffness = v.text()
            "sweep.fit" -> sweepFit = v.text()
            "sweep.tries" -> sweepTries = v.text()
            "sweep.message" -> sweepMessage = v.text()
            "sweep.messageTone" -> sweepMessageTone = v.word(Tone.entries)
            "sweep.stiffnessTitle" -> sweepStiffnessTitle = v.text()
            "sweep.curveTitle" -> sweepCurveTitle = v.text()
            "sweep.curveState" -> sweepCurveState = v.text()
            "sweep.curveTone" -> sweepCurveTone = v.word(Tone.entries)
            "sweep.locked" -> sweepLocked = v.bool()
            "sweep.unlocked" -> sweepUnlocked = v.bool()
            "sweep.canLock" -> sweepCanLock = v.bool()
            "sweep.hasWeak" -> sweepHasWeak = v.bool()
            "check.key" -> checkKey = v.text()
            "check.keyDetail" -> checkKeyDetail = v.text()
            "check.intervals" -> checkIntervals = v.jsonArray.map { it.option() }
            "check.interval" -> checkInterval = v.text()
            "check.title" -> checkTitle = v.text()
            "check.expected" -> checkExpected = v.text()
            "check.heard" -> checkHeard = v.text()
            "check.heardTone" -> checkHeardTone = v.word(Tone.entries)
            "check.sure" -> checkSure = v.text()
            "check.verdict" -> checkVerdict = v.text()
            "check.verdictTone" -> checkVerdictTone = v.word(Tone.entries)
            "check.offBy" -> checkOffBy = v.number()
            "check.offByShown" -> checkOffByShown = v.text()
            "check.saved" -> checkSaved = v.jsonArray.map { it.row() }
            "octave.name" -> octaveName = v.text()
            "octave.width" -> octaveWidth = v.text()
            "octave.widthTone" -> octaveWidthTone = v.word(Tone.entries)
            "octave.widthDetail" -> octaveWidthDetail = v.text()
            "octave.stage" -> octaveStage = v.text()
            "octave.stageTone" -> octaveStageTone = v.word(Tone.entries)
            "octave.verdict" -> octaveVerdict = v.text()
            "octave.pairs" -> octavePairs = v.jsonArray.map { it.row() }
            "octave.guide" -> octaveGuide = v.jsonArray.map { it.row() }
            "octave.has" -> octaveHas = v.bool()
            "octave.none" -> octaveNone = v.bool()
            "octave.log" -> octaveLog = v.jsonArray.map { it.row() }
            "octave.testKey" -> octaveTestKey = v.text()
            "octave.testWidth" -> octaveTestWidth = v.number()
            "octave.testWidthShown" -> octaveTestWidthShown = v.text()
            "client.title" -> clientTitle = v.text()
            "client.subtitle" -> clientSubtitle = v.text()
            "client.visit" -> clientVisit = v.text()
            "client.visits" -> clientVisits = v.jsonArray.map { it.option() }
            "client.view" -> clientView = v.text()
            "client.presenting" -> clientPresenting = v.bool()
            "client.working" -> clientWorking = v.bool()
            "client.averageTitle" -> clientAverageTitle = v.text()
            "client.average" -> clientAverage = v.text()
            "client.averageDetail" -> clientAverageDetail = v.text()
            "client.within" -> clientWithin = v.text()
            "client.withinDetail" -> clientWithinDetail = v.text()
            "client.clean" -> clientClean = v.text()
            "client.cleanDetail" -> clientCleanDetail = v.text()
            "client.has" -> clientHas = v.bool()
            "client.none" -> clientNone = v.bool()
            "client.playing" -> clientPlaying = v.text()
            "client.playTitle" -> clientPlayTitle = v.text()
            "client.playIcon" -> clientPlayIcon = v.word(IconName.entries)
            "client.selfTitle" -> clientSelfTitle = v.text()
            "client.selfProgress" -> clientSelfProgress = v.text()
            "client.selfKey" -> clientSelfKey = v.text()
            "client.selfWhere" -> clientSelfWhere = v.text()
            "client.selfMessage" -> clientSelfMessage = v.text()
            "client.selfTone" -> clientSelfTone = v.word(Tone.entries)
            "client.selfRunning" -> clientSelfRunning = v.bool()
            "client.selfDone" -> clientSelfDone = v.bool()
            "client.selfResults" -> clientSelfResults = v.jsonArray.map { it.row() }
            "client.selfCanSend" -> clientSelfCanSend = v.bool()
            "methods.curve" -> methodsCurve = v.text()
            "methods.curveOptions" -> methodsCurveOptions = v.jsonArray.map { it.option() }
            "methods.curveText" -> methodsCurveText = v.text()
            "methods.keyboardFit" -> methodsKeyboardFit = v.text()
            "methods.keyboardFitOptions" -> methodsKeyboardFitOptions = v.jsonArray.map { it.option() }
            "methods.keyboardFitText" -> methodsKeyboardFitText = v.text()
            "methods.stringFit" -> methodsStringFit = v.text()
            "methods.stringFitOptions" -> methodsStringFitOptions = v.jsonArray.map { it.option() }
            "methods.stringFitText" -> methodsStringFitText = v.text()
            "methods.showSweep" -> methodsShowSweep = v.bool()
            "methods.hasSweep" -> methodsHasSweep = v.bool()
            "methods.sweepDetail" -> methodsSweepDetail = v.text()
            "methods.curveName" -> methodsCurveName = v.text()
            "methods.changed" -> methodsChanged = v.bool()
            "plan.temperament" -> planTemperament = v.text()
            "plan.temperamentOptions" -> planTemperamentOptions = v.jsonArray.map { it.option() }
            "plan.temperamentName" -> planTemperamentName = v.text()
            "plan.temperamentText" -> planTemperamentText = v.text()
            "plan.temperamentGraph" -> planTemperamentGraph = v.text()
            "plan.temperamentCents" -> planTemperamentCents = v.text()
            "plan.raise" -> planRaise = v.text()
            "plan.raiseOptions" -> planRaiseOptions = v.jsonArray.map { it.option() }
            "plan.raiseName" -> planRaiseName = v.text()
            "plan.raiseText" -> planRaiseText = v.text()
            "plan.raiseGraph" -> planRaiseGraph = v.text()
            "plan.raiseOn" -> planRaiseOn = v.bool()
            "plan.cap" -> planCap = v.text()
            "plan.kind" -> planKind = v.text()
            "plan.raiseWarning" -> planRaiseWarning = v.text()
            "plan.hasRaiseWarning" -> planHasRaiseWarning = v.bool()
            "plan.order" -> planOrder = v.text()
            "plan.orderOptions" -> planOrderOptions = v.jsonArray.map { it.option() }
            "plan.orderText" -> planOrderText = v.text()
            "plan.changed" -> planChanged = v.bool()
            "steps.title" -> stepsTitle = v.text()
            "steps.list" -> stepsList = v.jsonArray.map { it.row() }
            "last.headline" -> lastHeadline = v.text()
            "last.summary" -> lastSummary = v.text()
            "last.has" -> lastHas = v.bool()
            "last.none" -> lastNone = v.bool()
            "last.methods" -> lastMethods = v.jsonArray.map { it.row() }
            "settings.a4" -> settingsA4 = v.number()
            "settings.curve" -> settingsCurve = v.text()
            "settings.temperament" -> settingsTemperament = v.text()
            "settings.temperamentOptions" -> settingsTemperamentOptions = v.jsonArray.map { it.option() }
            "settings.theme" -> settingsTheme = v.text()
            "settings.language" -> settingsLanguage = v.text()
            "settings.languageOptions" -> settingsLanguageOptions = v.jsonArray.map { it.option() }
            "settings.hasLanguages" -> settingsHasLanguages = v.bool()
            "settings.keyNames" -> settingsKeyNames = v.text()
            "settings.keyNamesOptions" -> settingsKeyNamesOptions = v.jsonArray.map { it.option() }
            "settings.newDetector" -> settingsNewDetector = v.bool()
            "settings.newPianos" -> settingsNewPianos = v.text()
            "settings.storage" -> settingsStorage = v.text()
            "settings.version" -> settingsVersion = v.text()
            "settings.screens" -> settingsScreens = v.text()
            "settings.server" -> settingsServer = v.text()
            "settings.accountTitle" -> settingsAccountTitle = v.text()
            "settings.accountText" -> settingsAccountText = v.text()
            "settings.signedIn" -> settingsSignedIn = v.bool()
            "settings.signedOut" -> settingsSignedOut = v.bool()
            "settings.canSignIn" -> settingsCanSignIn = v.bool()
            "settings.canSync" -> settingsCanSync = v.bool()
            "settings.files" -> settingsFiles = v.text()
            "settings.mobileData" -> settingsMobileData = v.bool()
            "settings.asksMobileData" -> settingsAsksMobileData = v.bool()
            "settings.filesOnly" -> settingsFilesOnly = v.bool()
            "test.key" -> testKey = v.text()
            "test.keyOptions" -> testKeyOptions = v.jsonArray.map { it.option() }
            "test.strings" -> testStrings = v.text()
            "test.off" -> testOff = v.number()
            "test.offShown" -> testOffShown = v.text()
            "test.spread" -> testSpread = v.number()
            "test.spreadShown" -> testSpreadShown = v.text()
            "recording.session" -> recordingSession = v.text()
            "recording.condition" -> recordingCondition = v.text()
            "recording.parts" -> recordingParts = v.jsonArray.map { it.row() }
            "recording.total" -> recordingTotal = v.text()
            "recording.running" -> recordingRunning = v.bool()
            "recording.idle" -> recordingIdle = v.bool()
            "recording.big" -> recordingBig = v.text()
            "recording.how" -> recordingHow = v.text()
            "recording.progress" -> recordingProgress = v.text()
            "recording.message" -> recordingMessage = v.text()
            "recording.messageTone" -> recordingMessageTone = v.word(Tone.entries)
            "recording.needsReady" -> recordingNeedsReady = v.bool()
            "recording.needsDone" -> recordingNeedsDone = v.bool()
            "news.unread" -> newsUnread = v.bool()
            "news.list" -> newsList = v.jsonArray.map { it.row() }
            "areas.list" -> areasList = v.jsonArray.map { it.row() }
            else -> error("no live state called $key")
        }
    }
    fun text(key: StateKey): String = when (key) {
        StateKey.AppMicTitle -> appMicTitle
        StateKey.AppNotice -> appNotice
        StateKey.TodayDate -> todayDate
        StateKey.TodayVisit -> todayVisit
        StateKey.TodayStruck -> todayStruck
        StateKey.PianosSearch -> pianosSearch
        StateKey.PianoName -> pianoName
        StateKey.PianoVisit -> pianoVisit
        StateKey.PianoSearch -> pianoSearch
        StateKey.PianoNewName -> pianoNewName
        StateKey.PianoNewPlainLow -> pianoNewPlainLow
        StateKey.PianoRename -> pianoRename
        StateKey.PianoStrings -> pianoStrings
        StateKey.PianoPlainLow -> pianoPlainLow
        StateKey.PianoVisitInfo -> pianoVisitInfo
        StateKey.PianoWrongPiano -> pianoWrongPiano
        StateKey.PianoMoveIntro -> pianoMoveIntro
        StateKey.PianoMoveTo -> pianoMoveTo
        StateKey.ClientsSearch -> clientsSearch
        StateKey.ClientsTitle -> clientsTitle
        StateKey.ClientsNote -> clientsNote
        StateKey.ClientsFormTitle -> clientsFormTitle
        StateKey.ClientsName -> clientsName
        StateKey.ClientsPhone -> clientsPhone
        StateKey.ClientsEmail -> clientsEmail
        StateKey.ClientsAddress -> clientsAddress
        StateKey.ClientsFormNote -> clientsFormNote
        StateKey.PastText -> pastText
        StateKey.PastProblem -> pastProblem
        StateKey.PastSummary -> pastSummary
        StateKey.PastMore -> pastMore
        StateKey.PastAdd -> pastAdd
        StateKey.PastDone -> pastDone
        StateKey.PastUndo -> pastUndo
        StateKey.CardTitle -> cardTitle
        StateKey.CardSubtitle -> cardSubtitle
        StateKey.CardDue -> cardDue
        StateKey.CardStartTitle -> cardStartTitle
        StateKey.CardVisitTitle -> cardVisitTitle
        StateKey.CardClient -> cardClient
        StateKey.CardNewClient -> cardNewClient
        StateKey.CardMaker -> cardMaker
        StateKey.CardSerial -> cardSerial
        StateKey.CardYear -> cardYear
        StateKey.CardPlace -> cardPlace
        StateKey.CardEvery -> cardEvery
        StateKey.CardTunedBefore -> cardTunedBefore
        StateKey.CardNext -> cardNext
        StateKey.ServiceTitle -> serviceTitle
        StateKey.ServiceSubtitle -> serviceSubtitle
        StateKey.ServiceSummary -> serviceSummary
        StateKey.ServiceStruck -> serviceStruck
        StateKey.ServiceTuneTitle -> serviceTuneTitle
        StateKey.ServiceClient -> serviceClient
        StateKey.ServiceNote -> serviceNote
        StateKey.InvoiceTitle -> invoiceTitle
        StateKey.InvoiceSubtitle -> invoiceSubtitle
        StateKey.InvoiceClient -> invoiceClient
        StateKey.InvoiceBig -> invoiceBig
        StateKey.InvoiceBigTitle -> invoiceBigTitle
        StateKey.InvoiceStanding -> invoiceStanding
        StateKey.InvoicePlanDetail -> invoicePlanDetail
        StateKey.InvoiceRepeatTitle -> invoiceRepeatTitle
        StateKey.InvoiceShareTitle -> invoiceShareTitle
        StateKey.InvoicePageTitle -> invoicePageTitle
        StateKey.InvoiceNumber -> invoiceNumber
        StateKey.InvoiceOn -> invoiceOn
        StateKey.InvoiceDue -> invoiceDue
        StateKey.InvoiceNote -> invoiceNote
        StateKey.ItemsTitle -> itemsTitle
        StateKey.ItemsSearch -> itemsSearch
        StateKey.LineTitle -> lineTitle
        StateKey.LineText -> lineText
        StateKey.LineAmount -> lineAmount
        StateKey.LineUnit -> lineUnit
        StateKey.LineOffKind -> lineOffKind
        StateKey.PayPlanTotal -> payPlanTotal
        StateKey.PayPlanKind -> payPlanKind
        StateKey.PayPartTitle -> payPartTitle
        StateKey.PayPartComesTo -> payPartComesTo
        StateKey.PayPartKind -> payPartKind
        StateKey.PayPartUnit -> payPartUnit
        StateKey.PayPartDue -> payPartDue
        StateKey.EstimatesSummary -> estimatesSummary
        StateKey.EstimatesSearch -> estimatesSearch
        StateKey.EstimateTitle -> estimateTitle
        StateKey.EstimateTotal -> estimateTotal
        StateKey.EstimateStanding -> estimateStanding
        StateKey.EstimateUntil -> estimateUntil
        StateKey.EstimateInvoice -> estimateInvoice
        StateKey.RepeatsSummary -> repeatsSummary
        StateKey.RepeatTotal -> repeatTotal
        StateKey.RepeatStanding -> repeatStanding
        StateKey.RepeatEvery -> repeatEvery
        StateKey.RepeatNext -> repeatNext
        StateKey.RepeatUntil -> repeatUntil
        StateKey.NudgeTitle -> nudgeTitle
        StateKey.NudgeSubtitle -> nudgeSubtitle
        StateKey.NudgeText -> nudgeText
        StateKey.NudgeLetter -> nudgeLetter
        StateKey.PaySubtitle -> paySubtitle
        StateKey.PayUnit -> payUnit
        StateKey.PayTotal -> payTotal
        StateKey.PayTotalDetail -> payTotalDetail
        StateKey.PayItem -> payItem
        StateKey.PayClient -> payClient
        StateKey.PayRest -> payRest
        StateKey.PayTip -> payTip
        StateKey.PayHow -> payHow
        StateKey.PayGiven -> payGiven
        StateKey.PayChange -> payChange
        StateKey.PayCodeTitle -> payCodeTitle
        StateKey.PayNote -> payNote
        StateKey.PayDoneTitle -> payDoneTitle
        StateKey.PayDoneWord -> payDoneWord
        StateKey.PayDoneText -> payDoneText
        StateKey.PaymentTitle -> paymentTitle
        StateKey.PaymentUnit -> paymentUnit
        StateKey.PaymentHow -> paymentHow
        StateKey.PaymentOn -> paymentOn
        StateKey.PaymentNote -> paymentNote
        StateKey.RefundUnit -> refundUnit
        StateKey.RefundHow -> refundHow
        StateKey.RefundNote -> refundNote
        StateKey.RefundMost -> refundMost
        StateKey.RefundDoneTitle -> refundDoneTitle
        StateKey.EarningsSummary -> earningsSummary
        StateKey.EarningsMonth -> earningsMonth
        StateKey.EarningsYearTitle -> earningsYearTitle
        StateKey.EarningsYear -> earningsYear
        StateKey.EarningsOwed -> earningsOwed
        StateKey.EarningsOwedDetail -> earningsOwedDetail
        StateKey.EarningsShow -> earningsShow
        StateKey.EarningsSearch -> earningsSearch
        StateKey.EarningsEmpty -> earningsEmpty
        StateKey.ReportPeriod -> reportPeriod
        StateKey.ReportTaken -> reportTaken
        StateKey.ReportBefore -> reportBefore
        StateKey.ReportInvoiced -> reportInvoiced
        StateKey.ShopName -> shopName
        StateKey.ShopAddress -> shopAddress
        StateKey.ShopPhone -> shopPhone
        StateKey.ShopEmail -> shopEmail
        StateKey.ShopTaxNumber -> shopTaxNumber
        StateKey.ShopTax -> shopTax
        StateKey.ShopTerms -> shopTerms
        StateKey.ShopHowToPay -> shopHowToPay
        StateKey.ShopPaying -> shopPaying
        StateKey.ShopVenmo -> shopVenmo
        StateKey.ShopTips -> shopTips
        StateKey.ShopCurrency -> shopCurrency
        StateKey.ShopPricesDetail -> shopPricesDetail
        StateKey.ShopPriceName -> shopPriceName
        StateKey.ShopPriceUnit -> shopPriceUnit
        StateKey.InspectionSummary -> inspectionSummary
        StateKey.InspectionFinish -> inspectionFinish
        StateKey.PartTitle -> partTitle
        StateKey.PartSubtitle -> partSubtitle
        StateKey.PartHow -> partHow
        StateKey.PartAgainst -> partAgainst
        StateKey.PartNote -> partNote
        StateKey.PhotoTrouble -> photoTrouble
        StateKey.PhotoTitle -> photoTitle
        StateKey.PhotoSubtitle -> photoSubtitle
        StateKey.PhotoNote -> photoNote
        StateKey.PhotoPart -> photoPart
        StateKey.DueSummary -> dueSummary
        StateKey.DueUsual -> dueUsual
        StateKey.DueTitle -> dueTitle
        StateKey.DueSubtitle -> dueSubtitle
        StateKey.DueText -> dueText
        StateKey.DueLetter -> dueLetter
        StateKey.DueLater -> dueLater
        StateKey.ActivityTitle -> activityTitle
        StateKey.TuneWord -> tuneWord
        StateKey.TuneWhy -> tuneWhy
        StateKey.TuneLetter -> tuneLetter
        StateKey.TuneAccidental -> tuneAccidental
        StateKey.TuneOctave -> tuneOctave
        StateKey.TuneCents -> tuneCents
        StateKey.TuneCentsDetail -> tuneCentsDetail
        StateKey.TuneUnison -> tuneUnison
        StateKey.TuneTarget -> tuneTarget
        StateKey.TuneRing -> tuneRing
        StateKey.TuneWave -> tuneWave
        StateKey.TuneWaveDetail -> tuneWaveDetail
        StateKey.TuneLockTitle -> tuneLockTitle
        StateKey.TuneKeysSummary -> tuneKeysSummary
        StateKey.TuneGraph -> tuneGraph
        StateKey.TuneGraphZoomed -> tuneGraphZoomed
        StateKey.TuneCurveDetail -> tuneCurveDetail
        StateKey.TuneKeyDetail -> tuneKeyDetail
        StateKey.TuneTimeDetail -> tuneTimeDetail
        StateKey.TuneSpectrumDetail -> tuneSpectrumDetail
        StateKey.TunePartialsDetail -> tunePartialsDetail
        StateKey.TuneStiffnessDetail -> tuneStiffnessDetail
        StateKey.TuneSoundDetail -> tuneSoundDetail
        StateKey.TuneFilteredDetail -> tuneFilteredDetail
        StateKey.TuneRisesDetail -> tuneRisesDetail
        StateKey.TuneDecisionsDetail -> tuneDecisionsDetail
        StateKey.TuneTraceDetail -> tuneTraceDetail
        StateKey.TuneBeatsDetail -> tuneBeatsDetail
        StateKey.TuneBanner -> tuneBanner
        StateKey.TuneBannerButton -> tuneBannerButton
        StateKey.TuneSweepWhy -> tuneSweepWhy
        StateKey.TuneSweepButton -> tuneSweepButton
        StateKey.TuneCheckTitle -> tuneCheckTitle
        StateKey.TuneStep -> tuneStep
        StateKey.SweepPass -> sweepPass
        StateKey.SweepCount -> sweepCount
        StateKey.SweepTime -> sweepTime
        StateKey.SweepPerKey -> sweepPerKey
        StateKey.SweepKey -> sweepKey
        StateKey.SweepKeyState -> sweepKeyState
        StateKey.SweepPartials -> sweepPartials
        StateKey.SweepStiffness -> sweepStiffness
        StateKey.SweepFit -> sweepFit
        StateKey.SweepTries -> sweepTries
        StateKey.SweepMessage -> sweepMessage
        StateKey.SweepStiffnessTitle -> sweepStiffnessTitle
        StateKey.SweepCurveTitle -> sweepCurveTitle
        StateKey.SweepCurveState -> sweepCurveState
        StateKey.CheckKey -> checkKey
        StateKey.CheckKeyDetail -> checkKeyDetail
        StateKey.CheckInterval -> checkInterval
        StateKey.CheckTitle -> checkTitle
        StateKey.CheckExpected -> checkExpected
        StateKey.CheckHeard -> checkHeard
        StateKey.CheckSure -> checkSure
        StateKey.CheckVerdict -> checkVerdict
        StateKey.CheckOffByShown -> checkOffByShown
        StateKey.OctaveName -> octaveName
        StateKey.OctaveWidth -> octaveWidth
        StateKey.OctaveWidthDetail -> octaveWidthDetail
        StateKey.OctaveStage -> octaveStage
        StateKey.OctaveVerdict -> octaveVerdict
        StateKey.OctaveTestKey -> octaveTestKey
        StateKey.OctaveTestWidthShown -> octaveTestWidthShown
        StateKey.ClientTitle -> clientTitle
        StateKey.ClientSubtitle -> clientSubtitle
        StateKey.ClientVisit -> clientVisit
        StateKey.ClientView -> clientView
        StateKey.ClientAverageTitle -> clientAverageTitle
        StateKey.ClientAverage -> clientAverage
        StateKey.ClientAverageDetail -> clientAverageDetail
        StateKey.ClientWithin -> clientWithin
        StateKey.ClientWithinDetail -> clientWithinDetail
        StateKey.ClientClean -> clientClean
        StateKey.ClientCleanDetail -> clientCleanDetail
        StateKey.ClientPlaying -> clientPlaying
        StateKey.ClientPlayTitle -> clientPlayTitle
        StateKey.ClientSelfTitle -> clientSelfTitle
        StateKey.ClientSelfProgress -> clientSelfProgress
        StateKey.ClientSelfKey -> clientSelfKey
        StateKey.ClientSelfWhere -> clientSelfWhere
        StateKey.ClientSelfMessage -> clientSelfMessage
        StateKey.MethodsCurve -> methodsCurve
        StateKey.MethodsCurveText -> methodsCurveText
        StateKey.MethodsKeyboardFit -> methodsKeyboardFit
        StateKey.MethodsKeyboardFitText -> methodsKeyboardFitText
        StateKey.MethodsStringFit -> methodsStringFit
        StateKey.MethodsStringFitText -> methodsStringFitText
        StateKey.MethodsSweepDetail -> methodsSweepDetail
        StateKey.MethodsCurveName -> methodsCurveName
        StateKey.PlanTemperament -> planTemperament
        StateKey.PlanTemperamentName -> planTemperamentName
        StateKey.PlanTemperamentText -> planTemperamentText
        StateKey.PlanTemperamentGraph -> planTemperamentGraph
        StateKey.PlanTemperamentCents -> planTemperamentCents
        StateKey.PlanRaise -> planRaise
        StateKey.PlanRaiseName -> planRaiseName
        StateKey.PlanRaiseText -> planRaiseText
        StateKey.PlanRaiseGraph -> planRaiseGraph
        StateKey.PlanCap -> planCap
        StateKey.PlanKind -> planKind
        StateKey.PlanRaiseWarning -> planRaiseWarning
        StateKey.PlanOrder -> planOrder
        StateKey.PlanOrderText -> planOrderText
        StateKey.StepsTitle -> stepsTitle
        StateKey.LastHeadline -> lastHeadline
        StateKey.LastSummary -> lastSummary
        StateKey.SettingsCurve -> settingsCurve
        StateKey.SettingsTemperament -> settingsTemperament
        StateKey.SettingsTheme -> settingsTheme
        StateKey.SettingsLanguage -> settingsLanguage
        StateKey.SettingsKeyNames -> settingsKeyNames
        StateKey.SettingsNewPianos -> settingsNewPianos
        StateKey.SettingsStorage -> settingsStorage
        StateKey.SettingsVersion -> settingsVersion
        StateKey.SettingsScreens -> settingsScreens
        StateKey.SettingsServer -> settingsServer
        StateKey.SettingsAccountTitle -> settingsAccountTitle
        StateKey.SettingsAccountText -> settingsAccountText
        StateKey.SettingsFiles -> settingsFiles
        StateKey.TestKey -> testKey
        StateKey.TestStrings -> testStrings
        StateKey.TestOffShown -> testOffShown
        StateKey.TestSpreadShown -> testSpreadShown
        StateKey.RecordingSession -> recordingSession
        StateKey.RecordingCondition -> recordingCondition
        StateKey.RecordingTotal -> recordingTotal
        StateKey.RecordingBig -> recordingBig
        StateKey.RecordingHow -> recordingHow
        StateKey.RecordingProgress -> recordingProgress
        StateKey.RecordingMessage -> recordingMessage
        else -> error("${key.word} isn't text")
    }
    fun bool(key: StateKey): Boolean = when (key) {
        StateKey.AppMicOn -> appMicOn
        StateKey.AppHasNotice -> appHasNotice
        StateKey.AppTestPiano -> appTestPiano
        StateKey.TodayIsWorking -> todayIsWorking
        StateKey.TodayHasUnpaid -> todayHasUnpaid
        StateKey.TodayHasReady -> todayHasReady
        StateKey.TodayHasLately -> todayHasLately
        StateKey.PianosHasMany -> pianosHasMany
        StateKey.PianoHasMany -> pianoHasMany
        StateKey.PianoCanGoOn -> pianoCanGoOn
        StateKey.PianoAskNewVisit -> pianoAskNewVisit
        StateKey.PianoHasWrongPiano -> pianoHasWrongPiano
        StateKey.PianoCanMove -> pianoCanMove
        StateKey.ClientsNone -> clientsNone
        StateKey.ClientsHas -> clientsHas
        StateKey.ClientsHasEstimates -> clientsHasEstimates
        StateKey.ClientsHasRepeats -> clientsHasRepeats
        StateKey.ClientsIsNew -> clientsIsNew
        StateKey.ClientsCanAdd -> clientsCanAdd
        StateKey.ClientsCanDelete -> clientsCanDelete
        StateKey.ClientsAskDelete -> clientsAskDelete
        StateKey.PastAsks -> pastAsks
        StateKey.PastHasProblem -> pastHasProblem
        StateKey.PastHas -> pastHas
        StateKey.PastHasMore -> pastHasMore
        StateKey.PastHasTrouble -> pastHasTrouble
        StateKey.PastCanAdd -> pastCanAdd
        StateKey.PastHasDone -> pastHasDone
        StateKey.PastHasBefore -> pastHasBefore
        StateKey.PastAskUndo -> pastAskUndo
        StateKey.CardCanLook -> cardCanLook
        StateKey.CardHasClient -> cardHasClient
        StateKey.CardHasPhotos -> cardHasPhotos
        StateKey.ServiceCanTune -> serviceCanTune
        StateKey.ServiceHasClient -> serviceHasClient
        StateKey.ServiceTuned -> serviceTuned
        StateKey.ServiceInvoiced -> serviceInvoiced
        StateKey.ServiceNotInvoiced -> serviceNotInvoiced
        StateKey.ServiceHasEstimates -> serviceHasEstimates
        StateKey.ServiceCanPay -> serviceCanPay
        StateKey.InvoiceNameless -> invoiceNameless
        StateKey.InvoiceIsChanged -> invoiceIsChanged
        StateKey.InvoiceHasSums -> invoiceHasSums
        StateKey.InvoiceHasPlan -> invoiceHasPlan
        StateKey.InvoiceNoPlan -> invoiceNoPlan
        StateKey.InvoiceCanRepeat -> invoiceCanRepeat
        StateKey.InvoiceHasPaid -> invoiceHasPaid
        StateKey.InvoiceCanEdit -> invoiceCanEdit
        StateKey.InvoiceCanShare -> invoiceCanShare
        StateKey.InvoiceCanPay -> invoiceCanPay
        StateKey.InvoiceCanRemind -> invoiceCanRemind
        StateKey.InvoiceCanDelete -> invoiceCanDelete
        StateKey.InvoiceCanCancel -> invoiceCanCancel
        StateKey.InvoiceAskDelete -> invoiceAskDelete
        StateKey.InvoiceAskCancel -> invoiceAskCancel
        StateKey.InvoiceIsCancelled -> invoiceIsCancelled
        StateKey.ItemsHasMany -> itemsHasMany
        StateKey.ItemsCanTakeOff -> itemsCanTakeOff
        StateKey.LineIsItem -> lineIsItem
        StateKey.LineIsOff -> lineIsOff
        StateKey.LineHasTax -> lineHasTax
        StateKey.LineTaxed -> lineTaxed
        StateKey.LineOffPercent -> lineOffPercent
        StateKey.LineOffFixed -> lineOffFixed
        StateKey.LineCanKeep -> lineCanKeep
        StateKey.PayPlanHasParts -> payPlanHasParts
        StateKey.PayPlanCanAdd -> payPlanCanAdd
        StateKey.PayPlanIsEstimate -> payPlanIsEstimate
        StateKey.PayPlanIsOver -> payPlanIsOver
        StateKey.PayPartIsRest -> payPartIsRest
        StateKey.PayPartIsOwn -> payPartIsOwn
        StateKey.PayPartPercent -> payPartPercent
        StateKey.PayPartFixed -> payPartFixed
        StateKey.EstimatesNone -> estimatesNone
        StateKey.EstimatesHas -> estimatesHas
        StateKey.EstimatesHasMany -> estimatesHasMany
        StateKey.EstimatesHasOver -> estimatesHasOver
        StateKey.EstimateIsChanged -> estimateIsChanged
        StateKey.EstimateCanEdit -> estimateCanEdit
        StateKey.EstimateCanSend -> estimateCanSend
        StateKey.EstimateCanSendAgain -> estimateCanSendAgain
        StateKey.EstimateCanAccept -> estimateCanAccept
        StateKey.EstimateCanAcceptEarly -> estimateCanAcceptEarly
        StateKey.EstimateCanDecline -> estimateCanDecline
        StateKey.EstimateCanReopen -> estimateCanReopen
        StateKey.EstimateCanInvoice -> estimateCanInvoice
        StateKey.EstimateIsInvoiced -> estimateIsInvoiced
        StateKey.EstimateCanDelete -> estimateCanDelete
        StateKey.EstimateAskDelete -> estimateAskDelete
        StateKey.RepeatsNone -> repeatsNone
        StateKey.RepeatsHas -> repeatsHas
        StateKey.RepeatsHasReady -> repeatsHasReady
        StateKey.RepeatIsReady -> repeatIsReady
        StateKey.RepeatCanMakeEarly -> repeatCanMakeEarly
        StateKey.RepeatIsStopped -> repeatIsStopped
        StateKey.RepeatCanStop -> repeatCanStop
        StateKey.RepeatHasMade -> repeatHasMade
        StateKey.RepeatCanDelete -> repeatCanDelete
        StateKey.RepeatAskDelete -> repeatAskDelete
        StateKey.PayIsOpen -> payIsOpen
        StateKey.PayIsPart -> payIsPart
        StateKey.PayIsQuick -> payIsQuick
        StateKey.PayHasPrice -> payHasPrice
        StateKey.PayHasOpenInvoices -> payHasOpenInvoices
        StateKey.PayHasTips -> payHasTips
        StateKey.PayHasOwnTip -> payHasOwnTip
        StateKey.PayCanPickWay -> payCanPickWay
        StateKey.PayHasCash -> payHasCash
        StateKey.PayHasOwnGiven -> payHasOwnGiven
        StateKey.PayHasChange -> payHasChange
        StateKey.PayHasCode -> payHasCode
        StateKey.PayNeedsVenmo -> payNeedsVenmo
        StateKey.PayHasNote -> payHasNote
        StateKey.PayCanDone -> payCanDone
        StateKey.PayIsDone -> payIsDone
        StateKey.PaymentIsIn -> paymentIsIn
        StateKey.PaymentIsBack -> paymentIsBack
        StateKey.PaymentCanGiveBack -> paymentCanGiveBack
        StateKey.RefundCanDone -> refundCanDone
        StateKey.EarningsNone -> earningsNone
        StateKey.EarningsHas -> earningsHas
        StateKey.EarningsHasMany -> earningsHasMany
        StateKey.EarningsHasReady -> earningsHasReady
        StateKey.EarningsCanRemind -> earningsCanRemind
        StateKey.EarningsRemind -> earningsRemind
        StateKey.EarningsRefused -> earningsRefused
        StateKey.ReportHasItems -> reportHasItems
        StateKey.ReportCanExport -> reportCanExport
        StateKey.ShopHasTax -> shopHasTax
        StateKey.ShopCanVenmo -> shopCanVenmo
        StateKey.ShopVenmoWrong -> shopVenmoWrong
        StateKey.ShopHasVenmo -> shopHasVenmo
        StateKey.ShopVenmoBusiness -> shopVenmoBusiness
        StateKey.ShopPriceTaxed -> shopPriceTaxed
        StateKey.ShopPriceUsual -> shopPriceUsual
        StateKey.InspectionCanFinish -> inspectionCanFinish
        StateKey.InspectionHasMeasured -> inspectionHasMeasured
        StateKey.InspectionNotMeasured -> inspectionNotMeasured
        StateKey.PartHasAgainst -> partHasAgainst
        StateKey.PhotoCamera -> photoCamera
        StateKey.PhotoHasTrouble -> photoHasTrouble
        StateKey.PhotoAskDelete -> photoAskDelete
        StateKey.DueNone -> dueNone
        StateKey.DueHas -> dueHas
        StateKey.DueCanRemind -> dueCanRemind
        StateKey.DueRemind -> dueRemind
        StateKey.DueRefused -> dueRefused
        StateKey.TuneStrong -> tuneStrong
        StateKey.TuneFollowing -> tuneFollowing
        StateKey.TuneIsTrace -> tuneIsTrace
        StateKey.TuneIsBeats -> tuneIsBeats
        StateKey.TuneLocked -> tuneLocked
        StateKey.TuneGraphBig -> tuneGraphBig
        StateKey.TuneHasBanner -> tuneHasBanner
        StateKey.TuneNeedsSweep -> tuneNeedsSweep
        StateKey.TuneIsOpen -> tuneIsOpen
        StateKey.TuneHasCheck -> tuneHasCheck
        StateKey.TuneHasStep -> tuneHasStep
        StateKey.SweepLocked -> sweepLocked
        StateKey.SweepUnlocked -> sweepUnlocked
        StateKey.SweepCanLock -> sweepCanLock
        StateKey.SweepHasWeak -> sweepHasWeak
        StateKey.OctaveHas -> octaveHas
        StateKey.OctaveNone -> octaveNone
        StateKey.ClientPresenting -> clientPresenting
        StateKey.ClientWorking -> clientWorking
        StateKey.ClientHas -> clientHas
        StateKey.ClientNone -> clientNone
        StateKey.ClientSelfRunning -> clientSelfRunning
        StateKey.ClientSelfDone -> clientSelfDone
        StateKey.ClientSelfCanSend -> clientSelfCanSend
        StateKey.MethodsShowSweep -> methodsShowSweep
        StateKey.MethodsHasSweep -> methodsHasSweep
        StateKey.MethodsChanged -> methodsChanged
        StateKey.PlanRaiseOn -> planRaiseOn
        StateKey.PlanHasRaiseWarning -> planHasRaiseWarning
        StateKey.PlanChanged -> planChanged
        StateKey.LastHas -> lastHas
        StateKey.LastNone -> lastNone
        StateKey.SettingsHasLanguages -> settingsHasLanguages
        StateKey.SettingsNewDetector -> settingsNewDetector
        StateKey.SettingsSignedIn -> settingsSignedIn
        StateKey.SettingsSignedOut -> settingsSignedOut
        StateKey.SettingsCanSignIn -> settingsCanSignIn
        StateKey.SettingsCanSync -> settingsCanSync
        StateKey.SettingsMobileData -> settingsMobileData
        StateKey.SettingsAsksMobileData -> settingsAsksMobileData
        StateKey.SettingsFilesOnly -> settingsFilesOnly
        StateKey.RecordingRunning -> recordingRunning
        StateKey.RecordingIdle -> recordingIdle
        StateKey.RecordingNeedsReady -> recordingNeedsReady
        StateKey.RecordingNeedsDone -> recordingNeedsDone
        StateKey.NewsUnread -> newsUnread
        else -> error("${key.word} isn't bool")
    }
    fun number(key: StateKey): Double = when (key) {
        StateKey.PianoA4 -> pianoA4
        StateKey.LineCount -> lineCount
        StateKey.LineEach -> lineEach
        StateKey.LineStep -> lineStep
        StateKey.LineOffRate -> lineOffRate
        StateKey.LineOffAmount -> lineOffAmount
        StateKey.PayPartRate -> payPartRate
        StateKey.PayPartAmount -> payPartAmount
        StateKey.PayPartStep -> payPartStep
        StateKey.PayStep -> payStep
        StateKey.PayPrice -> payPrice
        StateKey.PayAmount -> payAmount
        StateKey.PayOwnTip -> payOwnTip
        StateKey.PayOwnGiven -> payOwnGiven
        StateKey.PaymentAmount -> paymentAmount
        StateKey.PaymentTip -> paymentTip
        StateKey.PaymentFee -> paymentFee
        StateKey.PaymentStep -> paymentStep
        StateKey.RefundAmount -> refundAmount
        StateKey.RefundStep -> refundStep
        StateKey.ShopTaxRate -> shopTaxRate
        StateKey.ShopPriceAmount -> shopPriceAmount
        StateKey.ShopPriceStep -> shopPriceStep
        StateKey.TuneProgress -> tuneProgress
        StateKey.CheckOffBy -> checkOffBy
        StateKey.OctaveTestWidth -> octaveTestWidth
        StateKey.SettingsA4 -> settingsA4
        StateKey.TestOff -> testOff
        StateKey.TestSpread -> testSpread
        else -> error("${key.word} isn't number")
    }
    fun tone(key: StateKey): Tone = when (key) {
        StateKey.InvoiceTone -> invoiceTone
        StateKey.EstimateTone -> estimateTone
        StateKey.RepeatTone -> repeatTone
        StateKey.EarningsOwedTone -> earningsOwedTone
        StateKey.TuneTone -> tuneTone
        StateKey.TuneNoteTone -> tuneNoteTone
        StateKey.TuneCentsTone -> tuneCentsTone
        StateKey.TuneUnisonTone -> tuneUnisonTone
        StateKey.TuneBannerTone -> tuneBannerTone
        StateKey.SweepKeyTone -> sweepKeyTone
        StateKey.SweepMessageTone -> sweepMessageTone
        StateKey.SweepCurveTone -> sweepCurveTone
        StateKey.CheckHeardTone -> checkHeardTone
        StateKey.CheckVerdictTone -> checkVerdictTone
        StateKey.OctaveWidthTone -> octaveWidthTone
        StateKey.OctaveStageTone -> octaveStageTone
        StateKey.ClientSelfTone -> clientSelfTone
        StateKey.RecordingMessageTone -> recordingMessageTone
        else -> error("${key.word} isn't tone")
    }
    fun icon(key: StateKey): IconName = when (key) {
        StateKey.AppMicIcon -> appMicIcon
        StateKey.TuneLockIcon -> tuneLockIcon
        StateKey.ClientPlayIcon -> clientPlayIcon
        else -> error("${key.word} isn't icon")
    }
    fun rows(key: StateKey): List<Row> = when (key) {
        StateKey.TodayPianos -> todayPianos
        StateKey.TodayDue -> todayDue
        StateKey.TodayUnpaid -> todayUnpaid
        StateKey.TodayReady -> todayReady
        StateKey.TodayLately -> todayLately
        StateKey.PianosList -> pianosList
        StateKey.PianoList -> pianoList
        StateKey.PianoMoveGroups -> pianoMoveGroups
        StateKey.ClientsList -> clientsList
        StateKey.ClientsWays -> clientsWays
        StateKey.ClientsPianos -> clientsPianos
        StateKey.ClientsVisits -> clientsVisits
        StateKey.ClientsInvoices -> clientsInvoices
        StateKey.ClientsEstimates -> clientsEstimates
        StateKey.ClientsRepeats -> clientsRepeats
        StateKey.ClientsAddressRows -> clientsAddressRows
        StateKey.PastRows -> pastRows
        StateKey.PastTrouble -> pastTrouble
        StateKey.PastBefore -> pastBefore
        StateKey.CardPhotos -> cardPhotos
        StateKey.CardVisits -> cardVisits
        StateKey.ServicePhotos -> servicePhotos
        StateKey.ServiceEstimates -> serviceEstimates
        StateKey.ServiceInvoice -> serviceInvoice
        StateKey.InvoiceLines -> invoiceLines
        StateKey.InvoiceSums -> invoiceSums
        StateKey.InvoicePlan -> invoicePlan
        StateKey.InvoicePayments -> invoicePayments
        StateKey.ItemsList -> itemsList
        StateKey.PayPlanParts -> payPlanParts
        StateKey.EstimatesOpen -> estimatesOpen
        StateKey.EstimatesOver -> estimatesOver
        StateKey.RepeatsList -> repeatsList
        StateKey.RepeatsReady -> repeatsReady
        StateKey.RepeatMade -> repeatMade
        StateKey.NudgeWays -> nudgeWays
        StateKey.PayOpenInvoices -> payOpenInvoices
        StateKey.EarningsList -> earningsList
        StateKey.EarningsReady -> earningsReady
        StateKey.ReportSums -> reportSums
        StateKey.ReportWays -> reportWays
        StateKey.ReportItems -> reportItems
        StateKey.ShopAddressRows -> shopAddressRows
        StateKey.ShopPrices -> shopPrices
        StateKey.InspectionMeasured -> inspectionMeasured
        StateKey.InspectionParts -> inspectionParts
        StateKey.PartPhotos -> partPhotos
        StateKey.PhotoOne -> photoOne
        StateKey.DueList -> dueList
        StateKey.DueSoon -> dueSoon
        StateKey.DueWays -> dueWays
        StateKey.ActivityList -> activityList
        StateKey.TuneHistory -> tuneHistory
        StateKey.TuneDecisions -> tuneDecisions
        StateKey.CheckSaved -> checkSaved
        StateKey.OctavePairs -> octavePairs
        StateKey.OctaveGuide -> octaveGuide
        StateKey.OctaveLog -> octaveLog
        StateKey.ClientSelfResults -> clientSelfResults
        StateKey.StepsList -> stepsList
        StateKey.LastMethods -> lastMethods
        StateKey.RecordingParts -> recordingParts
        StateKey.NewsList -> newsList
        StateKey.AreasList -> areasList
        else -> error("${key.word} isn't rows")
    }
    fun options(key: StateKey): List<Option> = when (key) {
        StateKey.PianoNewPlainLowOptions -> pianoNewPlainLowOptions
        StateKey.PianoPlainLowOptions -> pianoPlainLowOptions
        StateKey.PianoMoveToOptions -> pianoMoveToOptions
        StateKey.CardClientOptions -> cardClientOptions
        StateKey.CardEveryOptions -> cardEveryOptions
        StateKey.InvoiceClientOptions -> invoiceClientOptions
        StateKey.PayPlanKindOptions -> payPlanKindOptions
        StateKey.RepeatEveryOptions -> repeatEveryOptions
        StateKey.PayItemOptions -> payItemOptions
        StateKey.PayClientOptions -> payClientOptions
        StateKey.PayTipOptions -> payTipOptions
        StateKey.PayHowOptions -> payHowOptions
        StateKey.PayGivenOptions -> payGivenOptions
        StateKey.PaymentHowOptions -> paymentHowOptions
        StateKey.RefundHowOptions -> refundHowOptions
        StateKey.ReportPeriodOptions -> reportPeriodOptions
        StateKey.ShopTermsOptions -> shopTermsOptions
        StateKey.ShopTipsOptions -> shopTipsOptions
        StateKey.ShopCurrencyOptions -> shopCurrencyOptions
        StateKey.PartHowOptions -> partHowOptions
        StateKey.PhotoPartOptions -> photoPartOptions
        StateKey.DueUsualOptions -> dueUsualOptions
        StateKey.DueLaterOptions -> dueLaterOptions
        StateKey.CheckIntervals -> checkIntervals
        StateKey.ClientVisits -> clientVisits
        StateKey.MethodsCurveOptions -> methodsCurveOptions
        StateKey.MethodsKeyboardFitOptions -> methodsKeyboardFitOptions
        StateKey.MethodsStringFitOptions -> methodsStringFitOptions
        StateKey.PlanTemperamentOptions -> planTemperamentOptions
        StateKey.PlanRaiseOptions -> planRaiseOptions
        StateKey.PlanOrderOptions -> planOrderOptions
        StateKey.SettingsTemperamentOptions -> settingsTemperamentOptions
        StateKey.SettingsLanguageOptions -> settingsLanguageOptions
        StateKey.SettingsKeyNamesOptions -> settingsKeyNamesOptions
        StateKey.TestKeyOptions -> testKeyOptions
        else -> error("${key.word} isn't options")
    }
}

enum class ActionName(override val word: String) : Word {
    AppOpen("app.open"),
    AppClose("app.close"),
    AppTab("app.tab"),
    AppLeave("app.leave"),
    AppToggleMic("app.toggleMic"),
    AppShowWrongPiano("app.showWrongPiano"),
    AppClearNotice("app.clearNotice"),
    NewsToggle("news.toggle"),
    TodayGoOn("today.goOn"),
    TodayOpenVisit("today.openVisit"),
    PianosSetSearch("pianos.setSearch"),
    PianoOpen("piano.open"),
    PianoSetNewName("piano.setNewName"),
    PianoSetNewPlainLow("piano.setNewPlainLow"),
    PianoAdd("piano.add"),
    PianoSetName("piano.setName"),
    PianoSetPlainLow("piano.setPlainLow"),
    PianoSetA4("piano.setA4"),
    PianoExport("piano.export"),
    PianoAskNewVisit("piano.askNewVisit"),
    PianoCancelNewVisit("piano.cancelNewVisit"),
    PianoStartVisit("piano.startVisit"),
    PianoToggleMoveGroup("piano.toggleMoveGroup"),
    PianoSetMoveTo("piano.setMoveTo"),
    PianoMove("piano.move"),
    PianoSetSearch("piano.setSearch"),
    PianoGoOn("piano.goOn"),
    PianoKeepStrikes("piano.keepStrikes"),
    ClientsSetSearch("clients.setSearch"),
    ClientsOpen("clients.open"),
    ClientsNew("clients.new"),
    ClientsNewForPiano("clients.newForPiano"),
    ClientsEdit("clients.edit"),
    ClientsSetName("clients.setName"),
    ClientsSetPhone("clients.setPhone"),
    ClientsSetEmail("clients.setEmail"),
    ClientsSetAddress("clients.setAddress"),
    ClientsPickAddress("clients.pickAddress"),
    ClientsSetNote("clients.setNote"),
    ClientsAdd("clients.add"),
    ClientsAskDelete("clients.askDelete"),
    ClientsKeep("clients.keep"),
    ClientsDelete("clients.delete"),
    ClientsReach("clients.reach"),
    ClientsAddPiano("clients.addPiano"),
    PastSetText("past.setText"),
    PastPickFile("past.pickFile"),
    PastChange("past.change"),
    PastAdd("past.add"),
    PastAskUndo("past.askUndo"),
    PastUndo("past.undo"),
    PastKeep("past.keep"),
    CardOpen("card.open"),
    CardStart("card.start"),
    CardVisit("card.visit"),
    CardLook("card.look"),
    CardOpenSelfCheck("card.openSelfCheck"),
    CardSetClient("card.setClient"),
    CardSetNewClient("card.setNewClient"),
    CardOpenClient("card.openClient"),
    CardSetMaker("card.setMaker"),
    CardSetSerial("card.setSerial"),
    CardSetYear("card.setYear"),
    CardSetPlace("card.setPlace"),
    CardSetEvery("card.setEvery"),
    CardSetTunedBefore("card.setTunedBefore"),
    CardSetNext("card.setNext"),
    ServiceOpen("service.open"),
    ServiceTune("service.tune"),
    ServiceOpenClient("service.openClient"),
    ServiceSetNote("service.setNote"),
    ServiceSetTuned("service.setTuned"),
    InspectionPick("inspection.pick"),
    InspectionOpen("inspection.open"),
    InspectionRestFine("inspection.restFine"),
    PartSetHow("part.setHow"),
    PartSetNote("part.setNote"),
    PhotoTake("photo.take"),
    PhotoChoose("photo.choose"),
    PhotoOpen("photo.open"),
    PhotoSetNote("photo.setNote"),
    PhotoSetPart("photo.setPart"),
    PhotoAskDelete("photo.askDelete"),
    PhotoKeep("photo.keep"),
    PhotoDelete("photo.delete"),
    InvoiceOfVisit("invoice.ofVisit"),
    InvoiceOfClient("invoice.ofClient"),
    InvoiceOfNobody("invoice.ofNobody"),
    InvoiceOpen("invoice.open"),
    InvoiceCopy("invoice.copy"),
    InvoiceAdd("invoice.add"),
    InvoiceAddOwn("invoice.addOwn"),
    InvoiceAddOff("invoice.addOff"),
    InvoiceOpenLine("invoice.openLine"),
    InvoiceShare("invoice.share"),
    InvoiceTurnPage("invoice.turnPage"),
    InvoiceOpenPayment("invoice.openPayment"),
    InvoiceSetClient("invoice.setClient"),
    InvoiceSetNumber("invoice.setNumber"),
    InvoiceSetOn("invoice.setOn"),
    InvoiceSetDue("invoice.setDue"),
    InvoiceSetNote("invoice.setNote"),
    InvoiceAskDelete("invoice.askDelete"),
    InvoiceAskCancel("invoice.askCancel"),
    InvoiceKeep("invoice.keep"),
    InvoiceDelete("invoice.delete"),
    InvoiceCancel("invoice.cancel"),
    InvoiceRestore("invoice.restore"),
    InvoiceRepeat("invoice.repeat"),
    PayPlanSetKind("payPlan.setKind"),
    PayPlanOpenPart("payPlan.openPart"),
    PayPlanAdd("payPlan.add"),
    PayPartSetKind("payPart.setKind"),
    PayPartSetRate("payPart.setRate"),
    PayPartSetAmount("payPart.setAmount"),
    PayPartSetDue("payPart.setDue"),
    PayPartRemove("payPart.remove"),
    EstimateOfNobody("estimate.ofNobody"),
    EstimateOfClient("estimate.ofClient"),
    EstimateOfVisit("estimate.ofVisit"),
    EstimateOpen("estimate.open"),
    EstimateShare("estimate.share"),
    EstimateAccept("estimate.accept"),
    EstimateDecline("estimate.decline"),
    EstimateReopen("estimate.reopen"),
    EstimateInvoice("estimate.invoice"),
    EstimateSetUntil("estimate.setUntil"),
    EstimateCopy("estimate.copy"),
    EstimatesSetSearch("estimates.setSearch"),
    RepeatNew("repeat.new"),
    RepeatOpen("repeat.open"),
    RepeatMake("repeat.make"),
    RepeatMakeThis("repeat.makeThis"),
    RepeatSkip("repeat.skip"),
    RepeatStop("repeat.stop"),
    RepeatGoOn("repeat.goOn"),
    RepeatSetEvery("repeat.setEvery"),
    RepeatSetNext("repeat.setNext"),
    RepeatSetUntil("repeat.setUntil"),
    RepeatOpenMade("repeat.openMade"),
    ItemsSetSearch("items.setSearch"),
    LineSetText("line.setText"),
    LineSetCount("line.setCount"),
    LineSetEach("line.setEach"),
    LineSetTaxed("line.setTaxed"),
    LineSetOffKind("line.setOffKind"),
    LineSetOffRate("line.setOffRate"),
    LineSetOffAmount("line.setOffAmount"),
    LineKeep("line.keep"),
    LineRemove("line.remove"),
    NudgeOpen("nudge.open"),
    NudgeSetLetter("nudge.setLetter"),
    NudgeSend("nudge.send"),
    NudgeShare("nudge.share"),
    PayOpen("pay.open"),
    PayOfVisit("pay.ofVisit"),
    PayQuick("pay.quick"),
    PayFor("pay.for"),
    PaySetItem("pay.setItem"),
    PaySetPrice("pay.setPrice"),
    PaySetClient("pay.setClient"),
    PaySetAmount("pay.setAmount"),
    PaySetTip("pay.setTip"),
    PaySetOwnTip("pay.setOwnTip"),
    PaySetHow("pay.setHow"),
    PaySetGiven("pay.setGiven"),
    PaySetOwnGiven("pay.setOwnGiven"),
    PaySetNote("pay.setNote"),
    PaySendLink("pay.sendLink"),
    PayDone("pay.done"),
    PayUndo("pay.undo"),
    PayClose("pay.close"),
    PaymentSetAmount("payment.setAmount"),
    PaymentSetTip("payment.setTip"),
    PaymentSetFee("payment.setFee"),
    PaymentSetHow("payment.setHow"),
    PaymentSetOn("payment.setOn"),
    PaymentSetNote("payment.setNote"),
    PaymentRemove("payment.remove"),
    RefundOpen("refund.open"),
    RefundSetAmount("refund.setAmount"),
    RefundSetHow("refund.setHow"),
    RefundSetNote("refund.setNote"),
    RefundDone("refund.done"),
    EarningsShow("earnings.show"),
    EarningsSetSearch("earnings.setSearch"),
    EarningsPickMonth("earnings.pickMonth"),
    EarningsSetRemind("earnings.setRemind"),
    ReportSetPeriod("report.setPeriod"),
    ReportExport("report.export"),
    ShopSetName("shop.setName"),
    ShopSetAddress("shop.setAddress"),
    ShopPickAddress("shop.pickAddress"),
    AreasToggle("areas.toggle"),
    ShopSetPhone("shop.setPhone"),
    ShopSetEmail("shop.setEmail"),
    ShopSetTaxNumber("shop.setTaxNumber"),
    ShopSetTax("shop.setTax"),
    ShopSetTaxRate("shop.setTaxRate"),
    ShopSetTerms("shop.setTerms"),
    ShopSetHowToPay("shop.setHowToPay"),
    ShopSetCurrency("shop.setCurrency"),
    ShopSetVenmo("shop.setVenmo"),
    ShopSetVenmoBusiness("shop.setVenmoBusiness"),
    ShopTryVenmo("shop.tryVenmo"),
    ShopSetTips("shop.setTips"),
    ShopOpenPrice("shop.openPrice"),
    ShopAddPrice("shop.addPrice"),
    PriceSetName("price.setName"),
    PriceSetAmount("price.setAmount"),
    PriceSetTaxed("price.setTaxed"),
    PriceSetUsual("price.setUsual"),
    PriceRemove("price.remove"),
    DueOpen("due.open"),
    DueSetLetter("due.setLetter"),
    DueSend("due.send"),
    DueLater("due.later"),
    DueOpenCard("due.openCard"),
    DueSetUsual("due.setUsual"),
    DueSetRemind("due.setRemind"),
    ActivityOfClient("activity.ofClient"),
    TuneStep("tune.step"),
    TuneToggleLock("tune.toggleLock"),
    TuneStopFollowing("tune.stopFollowing"),
    TuneSetWave("tune.setWave"),
    TuneSkipSweep("tune.skipSweep"),
    TuneSweepFirst("tune.sweepFirst"),
    TuneCheck("tune.check"),
    TunePickKey("tune.pickKey"),
    TuneSlideKey("tune.slideKey"),
    TunePlayStrike("tune.playStrike"),
    TuneBanner("tune.banner"),
    TuneNextStep("tune.nextStep"),
    TunePreviousStep("tune.previousStep"),
    TuneShowGraph("tune.showGraph"),
    TuneSizeGraph("tune.sizeGraph"),
    TuneTapGraph("tune.tapGraph"),
    TuneZoomGraph("tune.zoomGraph"),
    TuneWholeGraph("tune.wholeGraph"),
    SweepSetPass("sweep.setPass"),
    SweepPickKey("sweep.pickKey"),
    SweepSlideKey("sweep.slideKey"),
    SweepRestart("sweep.restart"),
    SweepRedoWeak("sweep.redoWeak"),
    SweepSkip("sweep.skip"),
    SweepLockCurve("sweep.lockCurve"),
    SweepUnlockCurve("sweep.unlockCurve"),
    CheckStep("check.step"),
    CheckPickKey("check.pickKey"),
    CheckSlideKey("check.slideKey"),
    CheckSetInterval("check.setInterval"),
    CheckSetOffBy("check.setOffBy"),
    CheckStrike("check.strike"),
    CheckPlay("check.play"),
    OctaveSetTestKey("octave.setTestKey"),
    OctaveSetTestWidth("octave.setTestWidth"),
    OctaveStrike("octave.strike"),
    ClientSetVisit("client.setVisit"),
    ClientSetView("client.setView"),
    ClientPresent("client.present"),
    ClientStopPresenting("client.stopPresenting"),
    ClientPickKey("client.pickKey"),
    ClientPickPlot("client.pickPlot"),
    ClientPlayAll("client.playAll"),
    ClientStartSelfCheck("client.startSelfCheck"),
    ClientStopSelfCheck("client.stopSelfCheck"),
    ClientSkipKey("client.skipKey"),
    ClientSendSelfCheck("client.sendSelfCheck"),
    MethodsSetCurve("methods.setCurve"),
    MethodsSetShowSweep("methods.setShowSweep"),
    MethodsSetKeyboardFit("methods.setKeyboardFit"),
    MethodsSetStringFit("methods.setStringFit"),
    MethodsReset("methods.reset"),
    PlanSetTemperament("plan.setTemperament"),
    PlanSetRaise("plan.setRaise"),
    PlanSetCap("plan.setCap"),
    PlanSetKind("plan.setKind"),
    PlanSetOrder("plan.setOrder"),
    PlanReset("plan.reset"),
    StepsGo("steps.go"),
    SettingsSetA4("settings.setA4"),
    SettingsSetCurve("settings.setCurve"),
    SettingsSetTemperament("settings.setTemperament"),
    SettingsSetTheme("settings.setTheme"),
    SettingsSetLanguage("settings.setLanguage"),
    SettingsSetKeyNames("settings.setKeyNames"),
    SettingsSetTestPiano("settings.setTestPiano"),
    SettingsSetNewDetector("settings.setNewDetector"),
    SettingsSetMobileData("settings.setMobileData"),
    SettingsSetServer("settings.setServer"),
    SettingsSignIn("settings.signIn"),
    SettingsSignOut("settings.signOut"),
    SettingsSync("settings.sync"),
    TestSetKey("test.setKey"),
    TestSetStrings("test.setStrings"),
    TestSetOff("test.setOff"),
    TestSetSpread("test.setSpread"),
    TestStrike("test.strike"),
    TestCloser("test.closer"),
    TestNext("test.next"),
    TestNoise("test.noise"),
    TestStop("test.stop"),
    RecordingSetCondition("recording.setCondition"),
    RecordingNewSession("recording.newSession"),
    RecordingStart("recording.start"),
    RecordingPause("recording.pause"),
    RecordingReady("recording.ready"),
    RecordingDone("recording.done"),
    RecordingSkip("recording.skip"),
    RecordingExport("recording.export"),
}
/** What a control asks for, with the values the screen wrote down for it. */
data class ActionCall(val name: ActionName, val arguments: Map<String, JsonPrimitive> = emptyMap()) {
    fun with(name: String, value: String) = add(name, JsonPrimitive(value))
    fun with(name: String, value: Double) = add(name, JsonPrimitive(value))
    fun with(name: String, value: Boolean) = add(name, JsonPrimitive(value))
    private fun add(name: String, value: JsonPrimitive) = if (name in arguments) this else copy(arguments = arguments + (name to value))
    /** How the core takes it. */
    val json: String get() = JsonObject(arguments + ("do" to JsonPrimitive(name.word))).toString()
    companion object {
        fun from(e: JsonElement) = ActionCall(e.jsonObject.need("do").word(ActionName.entries), e.jsonObject.filterKeys { it != "do" }.mapValues { it.value.jsonPrimitive })
    }
}

/** A value written in the screen, or one read from live state. */
sealed interface Bind<out T> {
    data class Value<T>(val value: T) : Bind<T>
    data class State(val key: StateKey) : Bind<Nothing>
}
/** Words: a fixed text of the screen, or live state. */
sealed interface Wording {
    data class Fixed(val named: Named) : Wording
    data class State(val key: StateKey) : Wording
    companion object { fun from(e: JsonElement): Wording = if ("state" in e.jsonObject) State(e.key()) else Fixed(e.named()) }
}
data class Condition(val key: StateKey, val not: Boolean) { fun holds(live: LiveState) = live.bool(key) != not }
sealed interface Options {
    data class One(val id: String, val title: Named, val detail: Named?)
    data class Fixed(val list: List<One>) : Options
    data class State(val key: StateKey) : Options
    companion object { fun from(e: JsonElement): Options = if (e is JsonArray) Fixed(e.map { it.jsonObject.let { o -> One(o.need("id").text(), o.need("title").named(), o["detail"]?.named()) } }) else State(e.key()) }
}

/** Anything a screen can hold. Draw it with a `when` that has no `else`, so a new component stops the build until it is drawn. */
sealed interface ScreenNode {
    val id: String
    val visible: Condition?
    val grow: Double?
    /** When a fixed screen can't fit, the highest leave first. */
    val yields: Int

    /** Children side by side. */
    data class Row(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val gap: Space,
        val align: RowAlign,
        val wrap: Bind<Boolean>,
        val children: kotlin.collections.List<ScreenNode>,
    ) : ScreenNode

    /** Two parts: side by side where the window is wide or short, one above the other where it is narrow. */
    data class Split(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val share: Bind<Double>,
        val first: kotlin.collections.List<ScreenNode>,
        val second: kotlin.collections.List<ScreenNode>,
    ) : ScreenNode

    /** A surface with an optional heading. */
    data class Panel(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording?,
        val detail: Wording?,
        val children: kotlin.collections.List<ScreenNode>,
    ) : ScreenNode

    /** A group in a form or settings page, drawn as the platform's own grouped list. */
    data class Section(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording?,
        val footer: Wording?,
        val children: kotlin.collections.List<ScreenNode>,
    ) : ScreenNode

    /** Words. */
    data class Text(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val text: Wording,
        val style: TextStyle,
        val tone: Bind<Tone>,
        val align: TextAlign,
    ) : ScreenNode

    /** A small label over a value. An empty value is drawn as a light, muted dash: nothing read yet. The one `large` value of a screen stands in the middle, for what the screen is about; its tone colours the detail. */
    data class Stat(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val label: Wording,
        val value: Wording,
        val detail: Wording?,
        val tone: Bind<Tone>,
        val large: Bind<Boolean>,
    ) : ScreenNode

    /** A short word that marks a state. */
    data class Badge(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val text: Wording,
        val tone: Bind<Tone>,
    ) : ScreenNode

    /** Something to know now, with at most one thing to do about it. */
    data class Banner(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val text: Wording,
        val tone: Bind<Tone>,
        val button: Wording?,
        val action: ActionCall?,
    ) : ScreenNode

    /** What a place says when there is nothing in it yet. */
    data class Empty(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val icon: Bind<IconName>,
        val title: Wording,
        val text: Wording?,
    ) : ScreenNode

    /** Does one thing. With `iconOnly` the title is only read aloud; toolbar buttons with an icon always are. A `dot` on an icon says that something waits behind it. */
    data class Button(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording,
        val icon: Bind<IconName>?,
        val role: ButtonRole,
        val action: ActionCall,
        val enabled: Bind<Boolean>,
        val active: Bind<Boolean>,
        val fill: Bind<Boolean>,
        val iconOnly: Bind<Boolean>,
        val dot: Bind<Boolean>,
    ) : ScreenNode

    /** Pick one. `segmented` for two to five short words, `menu` for more, `list` where each option needs explaining, `tiles` for a few to hit without looking for them, side by side with an amount under each. */
    data class Choice(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording?,
        val value: StateKey,
        val options: Options,
        val style: ChoiceStyle,
        val action: ActionCall,
    ) : ScreenNode

    /** On or off. */
    data class Toggle(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording,
        val detail: Wording?,
        val value: StateKey,
        val action: ActionCall,
    ) : ScreenNode

    /** A number by feel. */
    data class Slider(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording,
        val value: StateKey,
        val shown: Wording,
        val min: Bind<Double>,
        val max: Bind<Double>,
        val step: Bind<Double>,
        val action: ActionCall,
    ) : ScreenNode

    /** A number by typing. */
    data class NumberField(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording,
        val value: StateKey,
        val unit: Wording?,
        val min: Bind<Double>,
        val max: Bind<Double>,
        val step: Bind<Double>,
        val action: ActionCall,
    ) : ScreenNode

    /** A line of words. `long` ones have room for several lines and grow with what is typed. `kind` says what is typed, for the keyboard and for what the device can fill in; `search` narrows what is listed below it. While something is typed in it, `rows` stand right under it, for what it may become; tapping one does `pick` with that row and is done typing. */
    data class TextField(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording,
        val placeholder: Wording?,
        val value: StateKey,
        val long: Bind<Boolean>,
        val kind: TextFieldKind,
        val action: ActionCall,
        val rows: StateKey?,
        val pick: ActionCall?,
    ) : ScreenNode

    /** A day, picked from the platform's own calendar. The value is written 2026-12-27, or is empty for none; `action` gets it the same way. */
    data class DateField(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording,
        val value: StateKey,
        val empty: Wording,
        val action: ActionCall,
    ) : ScreenNode

    /** A row that opens another screen. */
    data class Link(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val title: Wording,
        val detail: Wording?,
        val icon: Bind<IconName>?,
        val opens: ScreenId,
    ) : ScreenNode

    /** Rows from live state. Tapping a row does `action` with that row. A row's tone colours its trailing words, or its title when it has none. */
    data class List(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val items: StateKey,
        val action: ActionCall?,
        val empty: Wording?,
    ) : ScreenNode

    /** Rows from live state in groups that open and close. A row that is a `heading` begins a group; it is `selected` while the group is open, and tapping it does `action` with that row. Any other row stands under the heading before it, and its badge is a small heading over it and the rows after it. */
    data class GroupedList(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val items: StateKey,
        val action: ActionCall,
        val empty: Wording?,
    ) : ScreenNode

    /** Photos from live state, each a row whose id is the photo's. The app shows the picture it keeps under image/ and that id, with the row's title under it. Tapping one does `action` with that row. With `large` each one takes the whole width, and nothing is under it. */
    data class Photos(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val items: StateKey,
        val large: Bind<Boolean>,
        val action: ActionCall?,
        val empty: Wording?,
    ) : ScreenNode

    /** What the tuner is doing now, with a ring that fills while it measures. */
    data class Status(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val word: StateKey,
        val detail: StateKey,
        val tone: StateKey,
        val progress: StateKey,
        val strong: StateKey,
    ) : ScreenNode

    /** The big note and how many cents it is off. An empty letter or cents is drawn as a light, muted dash: nothing read yet. */
    data class Reading(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val letter: StateKey,
        val accidental: StateKey,
        val octave: StateKey,
        val noteTone: StateKey,
        val cents: StateKey,
        val centsTone: StateKey,
        val detail: StateKey,
    ) : ScreenNode

    /** Graphs to swipe through, under a row of their names that slides along and can be tapped. As many show at once as the room takes: one on a phone, more on a tablet or a desk. Each has its name, what it says now, and a button to make it larger. When `big`, one graph fills this place, swiping goes on to the next, and every part of the same column that `yields` steps aside. While one is zoomed in (`zoomed` names it), a drag moves the picture instead of turning the page, and a button shows it whole. */
    data class Graphs(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val value: StateKey,
        val big: StateKey,
        val zoomed: StateKey,
        val show: ActionCall,
        val size: ActionCall,
        val whole: ActionCall,
        val children: kotlin.collections.List<ScreenNode>,
    ) : ScreenNode

    /** One of the `graphs`: a drawing or a list. */
    data class Graph(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val name: String,
        val title: Wording,
        val detail: Wording?,
        val children: kotlin.collections.List<ScreenNode>,
    ) : ScreenNode

    /** A picture the core draws, line by line, so it is the same picture in every app. `action` gets where it was tapped (x, y). With `slide`, `action` is done as soon as a finger lands, and `slide` whenever it moves on, also when it has left the picture above or below, with where it is from left to right (x): so something small can be picked with a whole finger. With `zoom`, a pinch or the wheel does that action with how much closer (by), around where (x, y), and how far it was dragged (dx, dy), all as shares of its size; the core draws it again closer up. */
    data class Drawing(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
        val name: DrawingName,
        val label: Wording,
        val height: DrawingHeight,
        val action: ActionCall?,
        val slide: ActionCall?,
        val zoom: ActionCall?,
    ) : ScreenNode

    companion object {
        fun from(e: JsonElement): ScreenNode {
            val o = e.jsonObject
            val id = o.need("id").text()
            val visible = o["visible"]?.let { Condition(it.key(), it.jsonObject["not"]?.bool() ?: false) }
            val grow = o["grow"]?.number()
            val yields = o["yields"]?.int() ?: 0
            return when (val type = o.need("type").text()) {
                "row" -> Row(
                    id, visible, grow, yields,
                    gap = o["gap"]?.let { it.word(Space.entries) } ?: Space.S,
                    align = o["align"]?.let { it.word(RowAlign.entries) } ?: RowAlign.Center,
                    wrap = o["wrap"]?.let { it.bind { v -> v.bool() } } ?: Bind.Value(false),
                    children = o.need("children").jsonArray.map(::from),
                )
                "split" -> Split(
                    id, visible, grow, yields,
                    share = o["share"]?.let { it.bind { v -> v.number() } } ?: Bind.Value(0.500),
                    first = o.need("first").jsonArray.map(::from),
                    second = o.need("second").jsonArray.map(::from),
                )
                "panel" -> Panel(
                    id, visible, grow, yields,
                    title = o["title"]?.let { Wording.from(it) },
                    detail = o["detail"]?.let { Wording.from(it) },
                    children = o.need("children").jsonArray.map(::from),
                )
                "section" -> Section(
                    id, visible, grow, yields,
                    title = o["title"]?.let { Wording.from(it) },
                    footer = o["footer"]?.let { Wording.from(it) },
                    children = o.need("children").jsonArray.map(::from),
                )
                "text" -> Text(
                    id, visible, grow, yields,
                    text = o.need("text").let { Wording.from(it) },
                    style = o["style"]?.let { it.word(TextStyle.entries) } ?: TextStyle.Body,
                    tone = o["tone"]?.let { it.bind { v -> v.word(Tone.entries) } } ?: Bind.Value(Tone.Plain),
                    align = o["align"]?.let { it.word(TextAlign.entries) } ?: TextAlign.Start,
                )
                "stat" -> Stat(
                    id, visible, grow, yields,
                    label = o.need("label").let { Wording.from(it) },
                    value = o.need("value").let { Wording.from(it) },
                    detail = o["detail"]?.let { Wording.from(it) },
                    tone = o["tone"]?.let { it.bind { v -> v.word(Tone.entries) } } ?: Bind.Value(Tone.Plain),
                    large = o["large"]?.let { it.bind { v -> v.bool() } } ?: Bind.Value(false),
                )
                "badge" -> Badge(
                    id, visible, grow, yields,
                    text = o.need("text").let { Wording.from(it) },
                    tone = o["tone"]?.let { it.bind { v -> v.word(Tone.entries) } } ?: Bind.Value(Tone.Plain),
                )
                "banner" -> Banner(
                    id, visible, grow, yields,
                    text = o.need("text").let { Wording.from(it) },
                    tone = o["tone"]?.let { it.bind { v -> v.word(Tone.entries) } } ?: Bind.Value(Tone.Accent),
                    button = o["button"]?.let { Wording.from(it) },
                    action = o["action"]?.let { ActionCall.from(it) },
                )
                "empty" -> Empty(
                    id, visible, grow, yields,
                    icon = o.need("icon").let { it.bind { v -> v.word(IconName.entries) } },
                    title = o.need("title").let { Wording.from(it) },
                    text = o["text"]?.let { Wording.from(it) },
                )
                "button" -> Button(
                    id, visible, grow, yields,
                    title = o.need("title").let { Wording.from(it) },
                    icon = o["icon"]?.let { it.bind { v -> v.word(IconName.entries) } },
                    role = o["role"]?.let { it.word(ButtonRole.entries) } ?: ButtonRole.Secondary,
                    action = o.need("action").let { ActionCall.from(it) },
                    enabled = o["enabled"]?.let { it.bind { v -> v.bool() } } ?: Bind.Value(true),
                    active = o["active"]?.let { it.bind { v -> v.bool() } } ?: Bind.Value(false),
                    fill = o["fill"]?.let { it.bind { v -> v.bool() } } ?: Bind.Value(false),
                    iconOnly = o["iconOnly"]?.let { it.bind { v -> v.bool() } } ?: Bind.Value(false),
                    dot = o["dot"]?.let { it.bind { v -> v.bool() } } ?: Bind.Value(false),
                )
                "choice" -> Choice(
                    id, visible, grow, yields,
                    title = o["title"]?.let { Wording.from(it) },
                    value = o.need("value").let { it.key() },
                    options = o.need("options").let { Options.from(it) },
                    style = o["style"]?.let { it.word(ChoiceStyle.entries) } ?: ChoiceStyle.Menu,
                    action = o.need("action").let { ActionCall.from(it) },
                )
                "toggle" -> Toggle(
                    id, visible, grow, yields,
                    title = o.need("title").let { Wording.from(it) },
                    detail = o["detail"]?.let { Wording.from(it) },
                    value = o.need("value").let { it.key() },
                    action = o.need("action").let { ActionCall.from(it) },
                )
                "slider" -> Slider(
                    id, visible, grow, yields,
                    title = o.need("title").let { Wording.from(it) },
                    value = o.need("value").let { it.key() },
                    shown = o.need("shown").let { Wording.from(it) },
                    min = o.need("min").let { it.bind { v -> v.number() } },
                    max = o.need("max").let { it.bind { v -> v.number() } },
                    step = o.need("step").let { it.bind { v -> v.number() } },
                    action = o.need("action").let { ActionCall.from(it) },
                )
                "numberField" -> NumberField(
                    id, visible, grow, yields,
                    title = o.need("title").let { Wording.from(it) },
                    value = o.need("value").let { it.key() },
                    unit = o["unit"]?.let { Wording.from(it) },
                    min = o.need("min").let { it.bind { v -> v.number() } },
                    max = o.need("max").let { it.bind { v -> v.number() } },
                    step = o.need("step").let { it.bind { v -> v.number() } },
                    action = o.need("action").let { ActionCall.from(it) },
                )
                "textField" -> TextField(
                    id, visible, grow, yields,
                    title = o.need("title").let { Wording.from(it) },
                    placeholder = o["placeholder"]?.let { Wording.from(it) },
                    value = o.need("value").let { it.key() },
                    long = o["long"]?.let { it.bind { v -> v.bool() } } ?: Bind.Value(false),
                    kind = o["kind"]?.let { it.word(TextFieldKind.entries) } ?: TextFieldKind.Plain,
                    action = o.need("action").let { ActionCall.from(it) },
                    rows = o["rows"]?.let { it.key() },
                    pick = o["pick"]?.let { ActionCall.from(it) },
                )
                "dateField" -> DateField(
                    id, visible, grow, yields,
                    title = o.need("title").let { Wording.from(it) },
                    value = o.need("value").let { it.key() },
                    empty = o.need("empty").let { Wording.from(it) },
                    action = o.need("action").let { ActionCall.from(it) },
                )
                "link" -> Link(
                    id, visible, grow, yields,
                    title = o.need("title").let { Wording.from(it) },
                    detail = o["detail"]?.let { Wording.from(it) },
                    icon = o["icon"]?.let { it.bind { v -> v.word(IconName.entries) } },
                    opens = o.need("opens").let { it.word(ScreenId.entries) },
                )
                "list" -> List(
                    id, visible, grow, yields,
                    items = o.need("items").let { it.key() },
                    action = o["action"]?.let { ActionCall.from(it) },
                    empty = o["empty"]?.let { Wording.from(it) },
                )
                "groupedList" -> GroupedList(
                    id, visible, grow, yields,
                    items = o.need("items").let { it.key() },
                    action = o.need("action").let { ActionCall.from(it) },
                    empty = o["empty"]?.let { Wording.from(it) },
                )
                "photos" -> Photos(
                    id, visible, grow, yields,
                    items = o.need("items").let { it.key() },
                    large = o["large"]?.let { it.bind { v -> v.bool() } } ?: Bind.Value(false),
                    action = o["action"]?.let { ActionCall.from(it) },
                    empty = o["empty"]?.let { Wording.from(it) },
                )
                "status" -> Status(
                    id, visible, grow, yields,
                    word = o.need("word").let { it.key() },
                    detail = o.need("detail").let { it.key() },
                    tone = o.need("tone").let { it.key() },
                    progress = o.need("progress").let { it.key() },
                    strong = o.need("strong").let { it.key() },
                )
                "reading" -> Reading(
                    id, visible, grow, yields,
                    letter = o.need("letter").let { it.key() },
                    accidental = o.need("accidental").let { it.key() },
                    octave = o.need("octave").let { it.key() },
                    noteTone = o.need("noteTone").let { it.key() },
                    cents = o.need("cents").let { it.key() },
                    centsTone = o.need("centsTone").let { it.key() },
                    detail = o.need("detail").let { it.key() },
                )
                "graphs" -> Graphs(
                    id, visible, grow, yields,
                    value = o.need("value").let { it.key() },
                    big = o.need("big").let { it.key() },
                    zoomed = o.need("zoomed").let { it.key() },
                    show = o.need("show").let { ActionCall.from(it) },
                    size = o.need("size").let { ActionCall.from(it) },
                    whole = o.need("whole").let { ActionCall.from(it) },
                    children = o.need("children").jsonArray.map(::from),
                )
                "graph" -> Graph(
                    id, visible, grow, yields,
                    name = o.need("name").let { it.text() },
                    title = o.need("title").let { Wording.from(it) },
                    detail = o["detail"]?.let { Wording.from(it) },
                    children = o.need("children").jsonArray.map(::from),
                )
                "drawing" -> Drawing(
                    id, visible, grow, yields,
                    name = o.need("name").let { it.word(DrawingName.entries) },
                    label = o.need("label").let { Wording.from(it) },
                    height = o["height"]?.let { it.word(DrawingHeight.entries) } ?: DrawingHeight.Medium,
                    action = o["action"]?.let { ActionCall.from(it) },
                    slide = o["slide"]?.let { ActionCall.from(it) },
                    zoom = o["zoom"]?.let { ActionCall.from(it) },
                )
                else -> error("no component $type")
            }
        }
    }
}

data class Screen(
    val id: ScreenId, val title: Wording, val subtitle: Wording?, val titleOpens: ScreenId?, val layout: ScreenLayout, val live: Boolean,
    val opensAs: ScreenOpening, val toolbar: List<ScreenNode.Button>, val bar: List<ScreenNode>, val top: List<ScreenNode>, val body: List<ScreenNode>,
)
data class AppTab(val screen: ScreenId, val title: Named, val icon: IconName)
/** A part of the app with tabs of its own, and the button that leads out of it again. */
data class AppArea(val id: String, val leave: ScreenNode.Button?, val tabs: List<AppTab>)
/** Every screen, as the app came with them or with newer ones in place of some. */
class Pack private constructor(val start: ScreenId, private val areas: List<AppArea>, private val screens: Map<ScreenId, Screen>) {
    fun screen(id: ScreenId) = screens.getValue(id)
    fun area(tab: ScreenId) = areas.first { a -> a.tabs.any { it.screen == tab } }
    /** Takes the screens the core sends, a JSON list, in place of its own. Strict: anything this app doesn't know is an error. */
    fun with(newer: String) = Pack(start, areas, screens + screens(Json.parseToJsonElement(newer).jsonArray))
    companion object {
        fun from(json: String): Pack {
            val o = Json.parseToJsonElement(json).jsonObject
            val app = o.need("app").jsonObject
            return Pack(
                app.need("start").word(ScreenId.entries),
                app.need("areas").jsonArray.map { it.jsonObject }.map { a ->
                    val tabs = a.need("tabs").jsonArray.map { it.jsonObject }.map { AppTab(it.need("screen").word(ScreenId.entries), it.need("title").named(), it.need("icon").word(IconName.entries)) }
                    AppArea(a.need("id").text(), a["leave"]?.let { ScreenNode.from(it) as ScreenNode.Button }, tabs)
                },
                screens(o.need("screens").jsonArray),
            )
        }
        private fun screens(all: JsonArray) = all.map { it.jsonObject }.map { s ->
            Screen(
                s.need("id").word(ScreenId.entries), Wording.from(s.need("title")), s["subtitle"]?.let(Wording::from), s["titleOpens"]?.word(ScreenId.entries),
                s.need("layout").word(ScreenLayout.entries), s.need("live").bool(), s.need("opensAs").word(ScreenOpening.entries),
                s.need("toolbar").jsonArray.map { ScreenNode.from(it) as ScreenNode.Button }, s.need("bar").jsonArray.map(ScreenNode::from), s.need("top").jsonArray.map(ScreenNode::from), s.need("body").jsonArray.map(ScreenNode::from),
            )
        }.associateBy { it.id }
    }
}

private fun JsonObject.need(name: String): JsonElement = this[name] ?: error("missing $name")
private fun JsonElement.text() = jsonPrimitive.also { require(it.isString) }.content
private fun JsonElement.bool() = jsonPrimitive.boolean
private fun JsonElement.int() = jsonPrimitive.int
private fun JsonElement.number() = jsonPrimitive.double
private fun <T : Word> JsonElement.word(all: List<T>): T = text().let { w -> all.firstOrNull { it.word == w } ?: error("no word $w") }
private fun JsonElement.named() = Named(jsonObject.need("text").text())
private fun JsonElement.key(): StateKey = jsonObject.need("state").word(StateKey.entries)
private fun <T> JsonElement.bind(value: (JsonElement) -> T): Bind<T> = if (this is JsonObject) Bind.State(key()) else Bind.Value(value(this))
private fun JsonElement.option() = jsonObject.let { Option(it.need("id").text(), it.need("title").text(), it["detail"]?.text()) }
private fun JsonElement.row() = jsonObject.let { Row(it.need("id").text(), it.need("title").text(), it.need("detail").text(), it.need("trailing").text(), it.need("tone").word(Tone.entries), it.need("badge").text(), it.need("selected").bool(), it.need("heading").bool()) }
