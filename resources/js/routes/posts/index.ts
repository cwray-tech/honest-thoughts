import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
import reports from './reports'
import reaction from './reaction'
import comments from './comments'
/**
* @see \App\Http\Controllers\PostController::show
 * @see app/Http/Controllers/PostController.php:26
 * @route '/@{user}/{post}'
 */
export const show = (args: { user: string | { username: string }, post: string | { slug: string } } | [user: string | { username: string }, post: string | { slug: string } ], options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})

show.definition = {
    methods: ["get","head"],
    url: '/@{user}/{post}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\PostController::show
 * @see app/Http/Controllers/PostController.php:26
 * @route '/@{user}/{post}'
 */
show.url = (args: { user: string | { username: string }, post: string | { slug: string } } | [user: string | { username: string }, post: string | { slug: string } ], options?: RouteQueryOptions) => {
    if (Array.isArray(args)) {
        args = {
                    user: args[0],
                    post: args[1],
                }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
                        user: typeof args.user === 'object'
                ? args.user.username
                : args.user,
                                post: typeof args.post === 'object'
                ? args.post.slug
                : args.post,
                }

    return show.definition.url
            .replace('{user}', parsedArgs.user.toString())
            .replace('{post}', parsedArgs.post.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\PostController::show
 * @see app/Http/Controllers/PostController.php:26
 * @route '/@{user}/{post}'
 */
show.get = (args: { user: string | { username: string }, post: string | { slug: string } } | [user: string | { username: string }, post: string | { slug: string } ], options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\PostController::show
 * @see app/Http/Controllers/PostController.php:26
 * @route '/@{user}/{post}'
 */
show.head = (args: { user: string | { username: string }, post: string | { slug: string } } | [user: string | { username: string }, post: string | { slug: string } ], options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show.url(args, options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\PostController::show
 * @see app/Http/Controllers/PostController.php:26
 * @route '/@{user}/{post}'
 */
    const showForm = (args: { user: string | { username: string }, post: string | { slug: string } } | [user: string | { username: string }, post: string | { slug: string } ], options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: show.url(args, options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\PostController::show
 * @see app/Http/Controllers/PostController.php:26
 * @route '/@{user}/{post}'
 */
        showForm.get = (args: { user: string | { username: string }, post: string | { slug: string } } | [user: string | { username: string }, post: string | { slug: string } ], options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: show.url(args, options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\PostController::show
 * @see app/Http/Controllers/PostController.php:26
 * @route '/@{user}/{post}'
 */
        showForm.head = (args: { user: string | { username: string }, post: string | { slug: string } } | [user: string | { username: string }, post: string | { slug: string } ], options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: show.url(args, {
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    show.form = showForm
const posts = {
    reports: Object.assign(reports, reports),
reaction: Object.assign(reaction, reaction),
comments: Object.assign(comments, comments),
show: Object.assign(show, show),
}

export default posts