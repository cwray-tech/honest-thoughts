import { type RouteDefinition } from './../../../wayfinder'

/**
 * @see src/http/handlers/reading_places.rs
 * @route '/posts/{post}/reading-place'
 */
export const update = (post: number): RouteDefinition<'put'> => ({
    url: update.url(post),
    method: 'put',
})

update.url = (post: number) => `/posts/${post}/reading-place`

/**
 * @see src/http/handlers/reading_places.rs
 * @route '/posts/{post}/reading-place'
 */
export const destroy = (post: number): RouteDefinition<'delete'> => ({
    url: destroy.url(post),
    method: 'delete',
})

destroy.url = (post: number) => `/posts/${post}/reading-place`

const readingPlace = {
    update: Object.assign(update, update),
    destroy: Object.assign(destroy, destroy),
}

export default readingPlace
