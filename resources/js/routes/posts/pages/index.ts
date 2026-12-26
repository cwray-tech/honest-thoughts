import { queryParams, type RouteQueryOptions, type RouteDefinition } from './../../../wayfinder'
import { show as showPost } from './../index'

type PageArguments = { user: string, post: string, page: number }

/**
 * One page of a story. The first page lives at the story's own address.
 *
 * @see src/http/handlers/story_pages.rs
 * @route '/@{user}/{post}/{page}'
 */
export const show = (args: PageArguments, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})

show.definition = {
    methods: ["get","head"],
    url: '/@{user}/{post}/{page}',
} satisfies RouteDefinition<["get","head"]>

show.url = ({ user, post, page }: PageArguments, options?: RouteQueryOptions) => {
    if (page === 1) {
        return showPost.url({ user, post }, options)
    }

    return show.definition.url
            .replace('{user}', user)
            .replace('{post}', post)
            .replace('{page}', page.toString()) + queryParams(options)
}

const pages = {
    show: Object.assign(show, show),
}

export default pages
