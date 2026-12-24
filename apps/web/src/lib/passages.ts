import type { Language } from './exams';

export interface Passage {
  id: string;
  title: string;
  language: Language;
  text: string;
}

const lines = (...paragraphs: string[]) => paragraphs.join('\n\n');

/** Written for this project. */
export const passages: Passage[] = [
  {
    id: 'post-office',
    title: 'The village post office',
    language: 'english',
    text: lines(
      'The post office in a small village is rarely a large building. It is often a single room with a wooden counter, a weighing scale and a shelf of registers. Yet for many families it remains the most trusted public office within walking distance. People come here to send letters, to deposit their savings, to collect a pension and sometimes only to ask how a form should be filled.',
      'The person behind the counter knows most visitors by name. In the morning the mail bag arrives, and its contents are sorted by lane and house. By noon the letters are on their way, carried on a bicycle through fields and narrow streets. In the afternoon the work turns to money. Passbooks are updated, receipts are stamped, and the cash is counted twice before the doors are closed.',
      'In recent years this quiet routine has changed. A small machine now records each deposit, and a parcel can be followed from one city to another on a mobile phone. Payments that once took a week reach an account on the same day. The registers have not disappeared, but they are thinner than before, and fewer pages are filled by hand.',
      'Some feared that these changes would make the village office unnecessary. The opposite has often happened. As shops began to sell goods to distant customers, the number of parcels increased. Weavers, potters and farmers with spices or honey to sell now depend on the same counter that once handled only letters. A service that was built for messages has become a road to the market.',
      'The work still demands care. A wrong digit in an account number can delay a payment, and a careless address can send a parcel to another state. New staff are therefore taught to read every entry aloud before they save it. Speed is useful, they are told, but accuracy is what people remember. A customer will forgive a queue of ten minutes. The same customer will not easily forgive a lost month of savings.',
      'There are difficulties as well. The power supply is not always steady, and the network may fail on the very day that pensions are due. On such days the old registers return to the counter, and the entries are made in ink until the screen is bright again. Those who began their careers with a pen say that this is the best reason to keep both skills alive.',
      'What makes the office valuable is not the machine or the register. It is the assurance that someone will be there at the stated hour, that the rules will be the same for everyone, and that a question will receive a patient answer. Public service is built from such ordinary habits. They seldom appear in a report, but a village notices at once when they are missing, and it is grateful, in its own quiet way, when they are not.',
      'In the evening the shutters come down and the bag for the city is sealed. The last bus takes it to the railway station, where it joins hundreds of others. By the next morning a letter written under a neem tree will be on a desk far away, and the room with the wooden counter will be open again.',
    ),
  },
  {
    id: 'groundwater',
    title: 'Water under the ground',
    language: 'english',
    text: lines(
      'Much of the water used in our homes and fields is never seen until it leaves the pump. It lies below the surface, held in the spaces between grains of sand and in the cracks of rock. Rain that falls today may take months, and in some places many years, to reach that depth. This is why groundwater should be treated as a savings account and not as an endless supply.',
      'When more water is drawn out than the rain can put back, the level begins to fall. At first the change is easy to ignore. A pump runs a little longer, or a well needs a deeper pipe. After some years the shallow wells go dry, and those who cannot afford to dig further must depend on their neighbours or on a tanker.',
      'The remedy begins with simple work. A small bund across a slope slows the flow of rain and gives it time to sink. A pond that has been cleared of silt can hold water for several more weeks. On the roof of a school or an office, a pipe and a filter can guide clean rain into a pit. None of these steps is costly, but each must be maintained every year.',
      'Farmers can save the largest share. Water given close to the root, drop by drop, feeds the plant and not the weeds. A field that is levelled well needs less water than one with hollows. In dry districts, the choice of crop matters even more than the method, because some crops ask for many times the water that others need.',
      'Records are as important as pipes. If the depth of a few wells is measured on the same day each month and written on a public board, everyone can see whether the level is rising or falling. A village that knows its balance can decide together how much to spend. Without a record, each family only guesses, and the deepest pump wins.',
      'Water that has been saved makes no noise and earns no applause. Its value is seen in a dry month, when the hand pump near the school still works and nobody has to walk far with an empty pot.',
    ),
  },
  {
    id: 'pustakalay',
    title: 'गाँव का पुस्तकालय',
    language: 'hindi',
    text: lines(
      'हमारे गाँव के पुराने पंचायत भवन में एक छोटा सा पुस्तकालय है। पहले उस कमरे में टूटी कुर्सियाँ और पुराने कागज रखे जाते थे। कुछ युवाओं ने मिलकर उसे साफ किया, दीवारों पर रंग लगाया और लकड़ी की दो अलमारियाँ बनवाईं। शुरू में वहाँ केवल चालीस किताबें थीं, जो लोगों ने अपने घरों से दी थीं।',
      'धीरे धीरे किताबों की संख्या बढ़ने लगी। शहर में काम करने वाले लोग जब त्योहार पर घर आते, तो अपने साथ कुछ किताबें भी लाते। किसी ने कहानियाँ दीं, किसी ने इतिहास की पुस्तकें और किसी ने परीक्षा की तैयारी की सामग्री। अब वहाँ बच्चों से लेकर बुजुर्गों तक सबके लिए कुछ न कुछ मिल जाता है।',
      'पुस्तकालय सुबह और शाम को खुलता है। सुबह वे विद्यार्थी आते हैं जो नौकरी की परीक्षाओं की तैयारी कर रहे हैं। उन्हें घर में शांत जगह नहीं मिलती, इसलिए यह कमरा उनके लिए बहुत उपयोगी है। शाम को छोटे बच्चे आते हैं और चित्रों वाली किताबें पढ़ते हैं। रविवार को कोई बड़ा व्यक्ति उन्हें एक कहानी सुनाता है।',
      'इस काम को चलाने के लिए कोई बड़ा नियम नहीं बनाया गया। जो किताब ले जाता है, वह अपना नाम और तारीख एक रजिस्टर में लिखता है। किताब समय पर लौटाना सबकी जिम्मेदारी है। यदि कोई पन्ना फट जाए, तो उसे वहीं बैठकर चिपकाया जाता है। इससे बच्चों ने चीजों को सँभालकर रखना सीखा है।',
      'पिछले साल वहाँ एक कंप्यूटर भी लगाया गया। अब विद्यार्थी टाइपिंग का अभ्यास करते हैं और आवेदन पत्र भी वहीं से भर लेते हैं। पहले इसके लिए उन्हें शहर जाना पड़ता था, जिसमें पूरा दिन और काफी पैसा लगता था। जो लोग कंप्यूटर चलाना जानते हैं, वे बाकी लोगों को सिखाते हैं।',
      'इस पुस्तकालय ने गाँव की आदतें बदल दी हैं। लोग अब खाली समय में अखबार पढ़ने आते हैं और खेती, स्वास्थ्य तथा शिक्षा पर बातें करते हैं। कई परिवारों ने अपने घर में भी पढ़ने का एक कोना बना लिया है। माता पिता देखते हैं कि बच्चे स्वयं किताब माँगने लगे हैं।',
      'कठिनाइयाँ भी कम नहीं हैं। बरसात में छत टपकती है और बिजली अक्सर चली जाती है। नई किताबें खरीदने के लिए पैसे भी सीमित हैं। फिर भी हर महीने गाँव के लोग थोड़ा थोड़ा योगदान देते हैं और काम रुकने नहीं देते।',
      'अब गाँव के लोग अगली योजना पर विचार कर रहे हैं। वे चाहते हैं कि पास के कमरे की मरम्मत करके वहाँ बैठने की जगह बढ़ाई जाए। कुछ किसानों ने लकड़ी देने की बात कही है और स्कूल के शिक्षक सप्ताह में दो दिन पढ़ाने को तैयार हैं। यदि सब कुछ ठीक रहा, तो अगले साल तक वहाँ पचास लोग एक साथ बैठकर पढ़ सकेंगे।',
      'किसी भी बड़े बदलाव की शुरुआत एक छोटे कदम से होती है। एक कमरा, कुछ किताबें और थोड़ी सी लगन मिलकर बहुत कुछ कर सकते हैं। यदि हर गाँव में ऐसी एक जगह हो, तो सीखने की इच्छा रखने वाले किसी भी बच्चे को दूर नहीं जाना पड़ेगा।',
    ),
  },
  {
    id: 'subah',
    title: 'सुबह की सैर',
    language: 'hindi',
    text: lines(
      'सुबह की सैर सबसे सरल व्यायाम है। इसके लिए न किसी मशीन की जरूरत होती है और न ही अधिक पैसे की। केवल आरामदायक जूते और थोड़ा सा समय चाहिए। जो लोग रोज सुबह टहलते हैं, वे दिन भर अपने काम में अधिक ताजगी अनुभव करते हैं।',
      'सूरज निकलने के समय हवा ठंडी और साफ होती है। सड़क पर वाहन कम होते हैं और पक्षियों की आवाज सुनाई देती है। ऐसे वातावरण में मन शांत रहता है। बहुत से लोग इसी समय दिन के कामों की योजना बना लेते हैं।',
      'शुरुआत धीरे करनी चाहिए। पहले सप्ताह में पंद्रह मिनट काफी हैं। शरीर को आदत हो जाने पर समय बढ़ाया जा सकता है। तेज चलते समय साँस इतनी सामान्य रहनी चाहिए कि आप आराम से बात कर सकें। थकान लगे तो कुछ देर रुक जाना ही ठीक है।',
      'नियम बनाए रखना सबसे कठिन काम है। इसके लिए किसी मित्र या पड़ोसी के साथ चलना अच्छा उपाय है। जब कोई साथ होता है, तो आलस कम आता है और बातचीत में समय का पता नहीं चलता। बच्चों को साथ ले जाने से उनमें भी अच्छी आदत बनती है।',
      'सैर के बाद थोड़ा पानी पीना और कुछ मिनट बैठना लाभदायक होता है। धीरे धीरे यह आदत जीवन का हिस्सा बन जाती है। छोटे प्रयास को रोज दोहराने से ही बड़ा परिणाम मिलता है।',
    ),
  },
];
