<?php

/**
 * Starter stories that give a fresh install something real to read.
 *
 * Body lines starting with "## " become section headings; every other line is a paragraph.
 * Comment and reaction authors refer to other pen names in this file by username.
 *
 * @return array<int, array{
 *     name: string,
 *     username: string,
 *     bio: string,
 *     stories: array<int, array{
 *         title: string,
 *         days_ago: int|null,
 *         body: array<int, string>,
 *         comments?: array<int, array{by: string, body: string, replies?: array<int, array{by: string, body: string}>}>
 *     }>
 * }>
 */
return [
    [
        'name' => 'Quiet Fox',
        'username' => 'quietfox',
        'bio' => 'Office job, loud family, quiet thoughts.',
        'stories' => [
            [
                'title' => 'I was good at my job and I still quit',
                'days_ago' => 2,
                'body' => [
                    'Everyone keeps asking what went wrong. Nothing went wrong. I got promoted twice in four years, my reviews were glowing, and my manager cried a little when I told her I was leaving.',
                    'That is the part nobody understands. We only have a story for quitting when something is broken. A bad boss, a toxic team, burnout you can point to. I did not have any of that. I just had a quiet, steady feeling every Sunday night that I was spending my one life getting very good at something I did not care about.',
                    '## Competence is a trap',
                    'When you are good at something, people hand you more of it. The reward for doing the work well is more of the work. Somewhere along the way my skills started making decisions for me, and I let them, because being good at things feels safe.',
                    'I do not have a grand plan. I have savings for about eight months, a library card, and a list of things I used to love before I got busy. That is either very brave or very stupid, and I have decided I am allowed to not know which yet.',
                    'If you are reading this from a desk on a Sunday night with that same steady feeling, I am not telling you to quit. I am just telling you the feeling is real, and you are not ungrateful for having it.',
                ],
                'comments' => [
                    [
                        'by' => 'paperlantern',
                        'body' => '"The reward for doing the work well is more of the work." I have read that sentence five times now.',
                        'replies' => [
                            ['by' => 'quietfox', 'body' => 'Took me four years to notice it. Hope it takes you less.'],
                        ],
                    ],
                    [
                        'by' => 'saltandcedar',
                        'body' => 'Eight months is plenty of time to remember what you love. Rooting for you.',
                    ],
                ],
            ],
            [
                'title' => 'I do not enjoy my kid’s baseball games',
                'days_ago' => 19,
                'body' => [
                    'There, I said it. I love my son more than anything, and I find his baseball games almost unbearably boring.',
                    'It is two hours on a metal bench. He is in right field, where nine-year-olds go when the coach is being kind. In a good game the ball comes to him once. I spend the rest of the time making small talk with parents whose names I keep forgetting.',
                    'I still go to every game. I clap when he walks. I bring the orange slices when it is our turn. On the drive home I ask him what his favourite part was, and he always says the snack stand.',
                    'I think a lot of parenting is this: showing up for things that matter to someone you love, even when they do not matter to you. Nobody tells you that the showing up is the whole point, and that you are allowed to be bored while you do it.',
                ],
                'comments' => [
                    [
                        'by' => 'grayharbor',
                        'body' => 'Former right fielder here. My dad came to every game and I knew he hated it. That is exactly why it meant so much.',
                    ],
                ],
            ],
            [
                'title' => 'Notes for a story about my grandfather’s garden',
                'days_ago' => null,
                'body' => [
                    'Tomatoes staked with old broom handles. The smell of the shed. He never said he loved anyone, but he always gave you the first ripe one.',
                    'Need to figure out how to end this without making it sad.',
                ],
            ],
        ],
    ],
    [
        'name' => 'Paper Lantern',
        'username' => 'paperlantern',
        'bio' => 'Middle-school teacher. Writing the things I can’t say in the staff room.',
        'stories' => [
            [
                'title' => 'Teaching is breaking the people who love it most',
                'days_ago' => 5,
                'body' => [
                    'I have taught seventh grade English for eleven years. I am good at it. Kids who hate reading leave my class with a favourite book. And I am more tired than I have ever been in my life.',
                    'It is not the kids. It is never really the kids. It is the forty emails a day, the new platform every August, the meetings about the meetings, the parents who treat a B-minus like a personal attack, and the creeping sense that the job is now everything except teaching.',
                    '## The ones who leave are the ones who cared',
                    'The teachers I have watched quit were not the lazy ones. They were the ones who stayed until six, who bought supplies with their own money, who lay awake worrying about one kid. Caring that much is not sustainable when the system treats it as a free resource.',
                    'I am not leaving this year. But I have started saying no to things, and the guilt from every no is enormous. I am writing this mostly so I can read it back in March, when I need reminding that protecting myself is not the same as abandoning my students.',
                ],
                'comments' => [
                    [
                        'by' => 'stillwater',
                        'body' => 'My mother taught for thirty years and said almost exactly this. Please keep saying no.',
                        'replies' => [
                            ['by' => 'paperlantern', 'body' => 'Thank you. Writing it down here felt like permission.'],
                        ],
                    ],
                    [
                        'by' => 'quietfox',
                        'body' => 'You are clearly one of the good ones. That is exactly why this is so hard.',
                    ],
                ],
            ],
            [
                'title' => 'A student told me I was the reason she stayed',
                'days_ago' => 27,
                'body' => [
                    'I got a letter in my staff mailbox last week. Handwritten, on lined paper torn from a notebook. A girl I taught four years ago, now finishing high school.',
                    'She wrote that the year she was in my class, she had decided she was not going to be alive by the summer. She never told me. I had no idea. I just remember that she liked poetry and always sat by the window.',
                    'She said that I wrote "this line is beautiful, keep going" in the margin of one of her poems, and that she kept the paper in her phone case for the rest of the year.',
                    'I do not remember writing it. That is what keeps me awake. Not that I did something good, but that I had no idea it mattered, and how many other margins I have left empty because I was tired.',
                    'Write the note. Say the kind thing. You will almost never know which one someone keeps.',
                ],
                'comments' => [
                    [
                        'by' => 'nightowlnurse',
                        'body' => 'I am crying at my desk on my lunch break. Thank you for this.',
                    ],
                ],
            ],
        ],
    ],
    [
        'name' => 'Salt & Cedar',
        'username' => 'saltandcedar',
        'bio' => 'Moved across the country for love. Still figuring out the rest.',
        'stories' => [
            [
                'title' => 'I moved for someone and I am lonely here',
                'days_ago' => 3,
                'body' => [
                    'Eighteen months ago I packed my life into a rental truck and moved two thousand miles so my partner could take a job they had dreamed about for a decade. It was the right decision. I would make it again. And I am lonelier than I have ever been.',
                    'Nobody warns you how hard it is to make friends as an adult in a new city. At home, I had friends I had known since I was six. Here, I have coworkers, a barista who remembers my order, and a neighbour who waves.',
                    '## The loneliness feels like ingratitude',
                    'The hardest part is that I cannot say it out loud at home. Every time I mention it, my partner looks guilty, and then I feel guilty for making them feel guilty. So mostly I say everything is fine.',
                    'I have joined a climbing gym. I go to a book club where I am the youngest person by twenty years. I am trying. But trying is exhausting when you remember that friendship used to just happen.',
                    'If you have moved somewhere for someone else, I would genuinely love to know how long it took before it felt like home.',
                ],
                'comments' => [
                    [
                        'by' => 'grayharbor',
                        'body' => 'About three years for me. It turned the year I stopped comparing it to home. You are doing all the right things.',
                        'replies' => [
                            ['by' => 'saltandcedar', 'body' => 'Three years is oddly comforting. It means I’m not failing, just early.'],
                        ],
                    ],
                    [
                        'by' => 'kintsugi',
                        'body' => 'Book club with people twenty years older is underrated. Some of my closest friends are retirees.',
                    ],
                ],
            ],
            [
                'title' => 'I am jealous of my best friend and I hate it',
                'days_ago' => 34,
                'body' => [
                    'My best friend just bought a house. She got engaged in the spring. She is pregnant now, and she called me first, before her own sister, and cried on the phone, and I cried too, and I meant it.',
                    'And then I hung up and sat in my car for twenty minutes feeling something ugly and small.',
                    'I am not jealous of her exactly. I do not want her house, or her fiancé, or a baby right now. I think I am jealous of how certain her life looks. Every milestone arrives in order, like a train schedule, and mine keeps getting delayed.',
                    'I have decided the jealousy is information, not character. It is telling me something about what I want and how I am measuring myself. It is not telling me that I am a bad friend.',
                    'I am going to her baby shower. I am buying the nicest gift on the registry. And I am going to keep feeling both things at once, because apparently that is what being a grown-up is.',
                ],
            ],
        ],
    ],
    [
        'name' => 'Gray Harbor',
        'username' => 'grayharbor',
        'bio' => 'Dad, engineer, recovering people-pleaser.',
        'stories' => [
            [
                'title' => 'My father doesn’t remember me anymore',
                'days_ago' => 8,
                'body' => [
                    'The first time my dad called me by my uncle’s name, we laughed about it. The second time, nobody laughed. Now, three years later, he is polite to me in the way you are polite to a nice stranger who has come to fix the boiler.',
                    'I visit every Sunday. I bring the crossword he used to do in pen. Sometimes he finishes a clue and his whole face changes, and for a few seconds he is completely himself. Then it is gone.',
                    '## Grieving someone who is still here',
                    'There is no ritual for this. No funeral, no casseroles. You lose someone slowly, a little each week, while still having to talk to doctors and fill out forms and argue with your siblings about money.',
                    'The thing that surprises me most is how angry I am. Not at him. At the time I wasted being too busy. All the phone calls I let go to voicemail because I would call back tomorrow.',
                    'If your parents still know who you are, call them back today. Even if it is boring. Especially if it is boring.',
                ],
                'comments' => [
                    [
                        'by' => 'stillwater',
                        'body' => 'My mum is two years into this. "Polite to a nice stranger" is exactly it. Sending you strength for Sunday.',
                    ],
                    [
                        'by' => 'paperlantern',
                        'body' => 'I called my dad after reading this. He talked about the weather for twenty minutes. It was perfect.',
                        'replies' => [
                            ['by' => 'grayharbor', 'body' => 'That is the best possible response to this post. Thank you.'],
                        ],
                    ],
                ],
            ],
            [
                'title' => 'I say yes to everything and I am drowning',
                'days_ago' => 41,
                'body' => [
                    'I volunteered to organise the office party. I am coaching my daughter’s soccer team. I said I would help my brother move on Saturday, and I said I would review a friend’s business plan on Saturday too.',
                    'I am not a generous person. I want to be clear about that. I am a scared person. Every yes is me trying to make sure nobody is ever disappointed in me.',
                    'My therapist asked me what I think happens if I say no. I said, "They will stop liking me." She asked whether I would stop liking someone who said no to me. Of course not. That double standard has been running my life.',
                    'This week I said no to three things. Nobody was angry. One person said "totally fine, thanks for letting me know." I had built a disaster in my head out of a sentence that took her four seconds to type.',
                ],
            ],
        ],
    ],
    [
        'name' => 'Stillwater',
        'username' => 'stillwater',
        'bio' => 'Two years sober. Writing it down so it stays real.',
        'stories' => [
            [
                'title' => 'Two years sober and nobody at work knows',
                'days_ago' => 1,
                'body' => [
                    'Today is two years. I celebrated with a coffee, a walk, and a meeting at lunch that I told my team was a dentist appointment.',
                    'Nobody at work knows. When people ask why I do not drink at the holiday party, I say I am driving, or training for a race, or on antibiotics. I have been on antibiotics a remarkable number of times.',
                    '## Why I keep the secret',
                    'It is not shame anymore, or not mostly. It is that I do not want to become a story. I do not want to be the sober one. I want to be the person who is good at spreadsheets and brings decent snacks to meetings.',
                    'But some days I wish I could say it out loud. Two years is the hardest thing I have ever done. Harder than my degree. Harder than my divorce. And I celebrated it alone at a coffee shop.',
                    'So I am saying it here, to strangers, under a name nobody knows. Two years. I did it. I am still doing it.',
                ],
                'comments' => [
                    [
                        'by' => 'kintsugi',
                        'body' => 'Congratulations. Two years is huge, and you deserve more than a coffee — but I am glad you had the coffee.',
                    ],
                    [
                        'by' => 'grayharbor',
                        'body' => 'Happy two years, stranger. Proud of you.',
                        'replies' => [
                            ['by' => 'stillwater', 'body' => 'I didn’t expect this to make me cry. Thank you.'],
                        ],
                    ],
                    [
                        'by' => 'saltandcedar',
                        'body' => 'This is exactly what this place is for. Congratulations.',
                    ],
                ],
            ],
            [
                'title' => 'I am relieved my mother is gone',
                'days_ago' => 22,
                'body' => [
                    'My mother died in March. At the funeral, people kept squeezing my hand and telling me how sorry they were, and I nodded and said thank you, and underneath it all I felt something I have never told anyone. Relief.',
                    'She was not a monster. She was funny, and she was a great cook, and the neighbours loved her. She was also cruel to me in small, precise ways for forty years, in ways nobody else ever saw.',
                    'For the last decade of her life I held my breath every time the phone rang. Now it does not ring. I keep waiting to feel guilty about how quiet it is, and I keep not feeling guilty.',
                    'I think grief for a difficult parent is not grief for the person. It is grief for the parent you should have had. I am sad about that, deeply. But I am not sad that it is over.',
                    'If you are carrying this feeling too, you are not a bad person. You are a tired one.',
                ],
            ],
        ],
    ],
    [
        'name' => 'Night Owl Nurse',
        'username' => 'nightowlnurse',
        'bio' => 'ICU nurse on nights. Thoughts written at 4 a.m.',
        'stories' => [
            [
                'title' => 'The things we don’t tell families at 4 a.m.',
                'days_ago' => 11,
                'body' => [
                    'At 4 a.m. the unit is quiet in a way that is not peaceful. The monitors are louder. The families who are still here are sleeping in chairs that were never designed for sleeping.',
                    'We do not tell them how often we check on their person when they are asleep. We do not tell them we notice when they have not eaten. We do not tell them that we sometimes go into the supply room and cry for exactly ninety seconds before we go back out.',
                    '## What I wish I could say',
                    'I wish I could tell them that their person is not alone. That when they go home to shower, someone holds the hand. That we talk to patients who cannot answer, because hearing is often the last thing to go.',
                    'I wish I could tell them that it is okay to go home and sleep. That sitting in the chair does not make them love their person more. That their person, if they could talk, would probably tell them to go eat something.',
                    'Mostly I just hand them a blanket and say, "Can I get you anything?" It is not enough. It is what I have.',
                ],
                'comments' => [
                    [
                        'by' => 'grayharbor',
                        'body' => 'A night nurse brought my wife a blanket and a sandwich when our son was in the ICU. We still talk about her. It was enough.',
                    ],
                ],
            ],
            [
                'title' => 'I do not want children and I am tired of explaining',
                'days_ago' => 30,
                'body' => [
                    'I am thirty-six. I do not want children. I have never wanted children. I have been explaining this to people since I was twenty-two, and I am done.',
                    'I am done with "you will change your mind." I am done with "who will look after you when you are old?" I am done with my aunt telling me at every family dinner that she was the same way, until she wasn’t.',
                    'I love children. I care for other people’s children for a living, sometimes in the worst moments of their lives. I do not need to have my own to understand what they mean.',
                    'I am not missing something. I am choosing something. My life is full: I have work that matters, people I love, a garden, and very good sleep on my days off. That is not a consolation prize. It is just my life.',
                ],
                'comments' => [
                    [
                        'by' => 'saltandcedar',
                        'body' => '"I am not missing something. I am choosing something." Saving this for the next family dinner.',
                    ],
                ],
            ],
        ],
    ],
    [
        'name' => 'Kintsugi',
        'username' => 'kintsugi',
        'bio' => 'Daughter of immigrants. Building things that sometimes break.',
        'stories' => [
            [
                'title' => 'My side project failed and I feel relieved',
                'days_ago' => 6,
                'body' => [
                    'For two years I spent every evening and weekend building an app. I told everyone about it. I had a logo, a landing page, a waiting list of three hundred people, and a plan to quit my job within a year.',
                    'Last month I shut it down. It never made more than forty dollars a month. The waiting list turned out to be people who liked the idea, not people who would pay.',
                    'I expected to be devastated. Instead, the first Saturday after I turned off the servers, I woke up and did not know what to do with myself, and it was wonderful.',
                    '## Failing on purpose',
                    'I think I had been afraid that if I stopped, it would mean I was not the kind of person who builds things. It turns out I am. I built something, learned a huge amount, and it did not work. Both of those things are true.',
                    'I am going to build something else eventually. But not this month. This month I am going to read novels and cook elaborate dinners and remember who I am when I am not trying to become someone else.',
                ],
                'comments' => [
                    [
                        'by' => 'quietfox',
                        'body' => 'Forty dollars a month is forty dollars more than most side projects. Enjoy the novels.',
                        'replies' => [
                            ['by' => 'kintsugi', 'body' => 'Ha. I’ll frame the Stripe dashboard.'],
                        ],
                    ],
                ],
            ],
            [
                'title' => 'My parents gave up everything and I want something different',
                'days_ago' => 45,
                'body' => [
                    'My parents left their country with two suitcases and a phone number. My father had been an engineer. Here, he drove a cab for eleven years. My mother cleaned offices at night so she could be home when we got back from school.',
                    'They did all of that so I could become a doctor. That was the deal, never spoken out loud but understood by everyone in the family.',
                    'I am not going to become a doctor. I write software, and I am thinking about leaving that to make furniture.',
                    'How do you tell people who sacrificed their whole lives for your future that the future they imagined is not the one you want? Every choice I make for myself feels like I am spending something that was not mine.',
                    'I am starting to believe that what they really wanted was not a doctor. It was a child who got to choose. I hope I am right. I am going to find out on Sunday, over dinner.',
                ],
                'comments' => [
                    [
                        'by' => 'paperlantern',
                        'body' => 'I hope Sunday went well. I think you are right about what they wanted.',
                    ],
                ],
            ],
        ],
    ],
];
